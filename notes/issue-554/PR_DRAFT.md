<!-- PR title: fix(markdown_layout): span ruled-table cells where a vertical rule stops -->

Fixes #554.

## Problem

In a ruled table, a row can have no vertical rule at a column boundary. Examples are a section
row, a note row, a header label over two columns, and a long body under a framed header. `main`
cuts the text of such a row at each column boundary. The words go into different cells, and the
row loses its reading order.

With this change, such a row becomes one cell that spans the columns (`colspan`). On 2,353
ParseBench-2 table and form pages, 411 pages change. No word is lost on any of them.

## Approach

The parser already has the drawn rules and the text positions. A row merges across a column
boundary only when two signals agree:

1. **No drawn rule.** No vertical segment covers 20% or more of the row band at that boundary.
   The check reads the raw segments, because the clustered segments fill the gap that a
   spanning row leaves.
2. **The text runs across the boundary.** A span crosses the boundary by 3pt on each side. Also,
   a word box covers the boundary, or the gap at the boundary is less than half the font height.

A merged cell then grows into the empty cells next to it, up to the next drawn rule. Its text
stays in reading order in the first cell of the group. When no text crosses a boundary, the
check stops before it reads the vertical segments. Most grids stop there.

## What changes in the output

- A ruled table with a spanning cell becomes a `Block::MergedTable` after the repeated-header
  split (`merge_spanned_tables`). The markdown shows it as an HTML `<table>` with `colspan`.
  `--extract-blocks` writes it as kind `merged_table`.
- `table_fix` cleans up the merged table through its span path. The clean-up and the underline
  and strike-through marks run in the same order as for other tables.
- When the clean-up leaves no span and at most one header row, the table goes back to a plain
  table. It then renders as on `main`.
- `Cell` gets a `covered` field. JSON writes it only when it is true.
- Some tables without a spanning cell also change. A line now stays with a table only when a
  cell holds one of its text items. On `main`, a word that a folded header repeats can make a
  line below the table look taken, and the parser drops the line.
- Plain text and the default `--format json` do not change. They are byte-identical on all
  4,296 ParseBench-2 PDFs. The E2E output check compares `--format json`, so we expect no
  `output-changed` label.

## Safeguards against regressions

Each rule below comes from a regression that we found on a benchmark or in a review.

| Rule | It prevents |
|---|---|
| **The build without merges decides if a grid is a table**, as on `main`. The prose test, the 70% text test, and the filled-cell comparison with a borderless run also read this build. This includes the prose filter of Smart mode, which runs when a layout model is present. The merges change only how an accepted table reads. | Tables that disappear. Decorative page frames that become tables. A frame around a whole form that wins against the real table (`japan--11_ISA_COE--p1`). |
| **Split evidence.** No merge occurs when one line of the row has separate text on both sides of the boundary. | Two header lines in one ruled row that join (`Change at Minimum Change at Maximum % %`). |
| **Overflow.** A span that crosses a boundary is the overflow of one cell when another span of its line follows in its columns. The gap must be 1.5 font heights or more. | Two column headers that join ("Mitosis" and "Meiosis"). |
| **Gap test.** Text near a boundary is not sufficient. A word must cover the boundary, or the gap must be small. | Separate amounts that join (`$ (32,766) $ (16,634)` on USPS 10-K p49). |
| **Number guard.** The parser cancels a merge that joins two neighbouring numbers when each number aligns with a number in another row. A digit-group space (`10 000`) stays one number. A lone currency sign goes with the number after it. | Values from different columns in one cell (`533,324,048 533,324,046 ...`). |
| **Values stay in one column.** The parser cancels a merge that holds only numbers and currency signs. Drawn rules on both sides of the merge keep it. A year label ("2023", "2024(1)(5)") is not a value. | A value spread over empty columns (`$ 21.3` over 5 columns on JNPR p82). A value joined to the next currency sign (`$ (1) $` on Victoria's Secret 10-K p55). |
| **Joined-run guard.** The parser cancels a merge when the boundary falls in the gap between two words. One word must be a number that aligns with numbers in other rows. The other word must align with a one-column value in 2 or more other rows. Two plain words do not count. | A label that runs into its value cell (`Accounts receivable, net 1,234`, `118 KR603001`). |
| **Growth stops at text.** A merged cell grows only into empty cells. An empty cell that two merged cells reach goes to neither. | Labels joined through empty cells ("Current Factor Amt" and "Proposed Factor Amt" on `dense_table_157`). |
| **Short rows keep their rules.** The band of a row loses a margin of at most a quarter of the row height. | A row under 6pt where no drawn rule counted (`dense_table_157`). |
| **Lines outside the grid make no merge.** A line that goes more than 6pt past the left or right edge of the grid makes no merge. A merged group without text stays as plain cells. | Empty spanning cells from text that starts outside the grid. |

## Header passes

Merges change what the header passes see. These rules keep the header correct:

- A row with text only in spanning cells is a group-label row. It folds into the header below
  ("North America" over "Revenue | Units" gives "North America Revenue").
- A row more than 3 times the median row height holds a paragraph, not a group label (a 10-K
  cover page inside a grid).
- A group label goes to each column of its group only when drawn rules bound the group.
- A merged note row is not a data row. On an earlier version, a note row at the bottom made all
  data rows into one header (Coca-Cola 10-K p48).
- When the header band has a merged cell, its bottom row reads the split cells. One text run can
  hold several labels ("Starter Growth Scale"). A band without merges reads as on `main`.
- When a table repeats its header, the group-label row above the repeat moves with it. Each part
  that starts with a group-label row gets one folded header row.

Title rows and captions:

- A title row is a row at the top of the grid with one cell over all columns. Titles stay out of
  the header fold. Thus the fold does not copy a title into each column label ("CANTEEN ROSTER
  ... Tue 26th").
- A caption covers 60% or more of the table width, or it starts within 5% of the left edge. A
  caption prints as a paragraph above the table. The global ruled pass also prints its captions.
- A short title in the middle stays in the table as one header cell over all columns ("Average
  Annual Premium*").
- When a full-width row lower in the grid has a row of cells below it, the top row is a section
  row. It stays in the table. A full-width row at the bottom is a note, and it does not count.
- The rows under a title stay header rows only when they hold column labels. Other rows go back
  to the body. Thus form rows do not become header rows.

## Benchmark results

All runs use one `main` binary (`4730ebd`) and one binary of this PR, with `--no-ocr`. The
Bench A/B workflow also runs on this PR. Its numbers can be different, because it uses its own
harness.

| Benchmark | Score | main | this PR | Change |
|---|---|---|---|---|
| ParseBench-2 (4,317 pages) | Official overall | 0.4673 | 0.4715 | **+0.0042** |
| ParseBench-2 | Tables dimension | 0.3592 | 0.3763 | **+0.0171** |
| ParseBench-2 | Forms dimension | 0.7170 | 0.7240 | **+0.0070** |
| olmOCR-bench (1,403 pages) | Table tests passed | 536 / 1,022 | 543 / 1,022 | **+7** (9 gained, 2 lost) |
| olmOCR-bench | Headers and footers | 427 / 760 | 425 / 760 | -2 |
| olmOCR-bench | The other 4 categories | | | No change |
| opendataloader-bench (200 docs) | Overall | 0.8867 | 0.8866 | -0.0001 |
| opendataloader-bench | Table structure (TEDS) | 0.8230 | 0.8201 | -0.0029 (1 doc) |

**Speed:** on 300 random table and form pages, the total time increases by about 3% (1.39 s to
1.43 s, the median of 3 rounds). Most of it is the second build of a table that has a merge.

<details>
<summary>ParseBench-2 details</summary>

| Dimension | main | this PR | Change |
|---|---|---|---|
| Tables | 0.3592 | 0.3763 | +0.0171 |
| Forms | 0.7170 | 0.7240 | +0.0070 |
| Text | 0.5495 | 0.5499 | +0.0004 |
| Formatting | 0.6866 | 0.6873 | +0.0007 |
| Layout | 0.4806 | 0.4805 | -0.0000 |
| Charts | 0.0108 | 0.0109 | +0.0001 |
| **Overall** | **0.4673** | **0.4715** | **+0.0042** |

The score is `table_next` for tables and `forms_v2` for forms. The "all pages" columns give the
official subset scores. For the 4 table subsets that are new in ParseBench-2, the change per
page uses only the pages that are not also in ParseBench v1. Each interval is a 95% bootstrap
interval of the mean change per page.

| Subset | Pages | main, all pages | this PR, all pages | Change per page | Better / worse |
|---|---|---|---|---|---|
| `complex_table_headers` | 149 | 0.0522 | 0.0541 | | |
| `financial_tables` | 319 | 0.2691 | 0.2795 | | |
| `insurance_filing_tables` | 412 | 0.3575 | 0.3891 | | |
| `dense_tables` | 373 | 0.4708 | 0.4759 | | |
| The 4 subsets above, pages not in v1 | 1,239 | | | +0.0149 [+0.0093, +0.0208] | 122 / 13 |
| `tables` (the ParseBench v1 pages) | 500 | 0.4309 | 0.4529 | +0.0220 [+0.0145, +0.0301] | 51 / 2 |
| `forms` | 500 | 0.6930 | 0.7005 | +0.0075 [+0.0048, +0.0106] | 53 / 5 |
| `fillable_forms` | 100 | 0.8849 | 0.8882 | +0.0033 [+0.0010, +0.0063] | 10 / 1 |
| `strikeout` | 128 | 0.7540 | 0.7646 | +0.0106 | 3 / 0 |
| `underline` | 125 | 0.6120 | 0.6120 | 0.0000 | 0 / 0 |
| `text`, `charts`, `layout`, `headings` | 1,711 | | | about 0 | |

**Note:** the development used ParseBench-2 to find regressions. Thus these subsets are not a
clean held-out test. olmOCR-bench and opendataloader-bench helped with the title rule and with
the checks after the rebase.

**Pages that score lower.** We compared each ParseBench-2 page that scores lower with an image
of the page. Of the 23 pages, 18 read better with this PR, 3 are neutral, and 2 are wrong on
`main` too. None reads worse. On the 18 pages, the score drop comes from how the scorer reads
the output:

- **Side-by-side tables** (`dense_table_289`, `dense_table_290`: 0.93 to 0). The page has three
  tax tables side by side. Both `main` and this PR give one wide table. The scorer splits the
  pipe table of `main` into three, but it does not split the HTML table. It then reports 178
  rows as missing. These two pages give a total drop of 1.86 (the sum of the per-page drops).
  This is the largest cause of the table losses.
- **Folded headers.** On `dense_table_313`, the reference has "Component" over columns A to M.
  This PR gives the folded header "Component A ... Component M". `main` gives "Component" over
  two columns only. The score goes from 1.00 to 0.95.
- **Whole cells read as extra values (forms).** A caption that is now one cell can hold printed
  text. The scorer reads this text as an invented value ("( 7 )" on a Mexico form).
- **Titles and captions** (`us--44_N-600--p11`). A caption now prints whole above the table, and
  the cells are whole. The score goes down by 0.02.

**Answer keys.** The ParseBench README says that the v1 pages (the `tables` subset) are
human-verified. For the new ParseBench-2 subsets, only `dense_tables` gives review tags: 17 of
373 pages have `gt_reviewed`, and 281 have only `gt_draft`. The other subsets have no review
tag.

</details>

<details>
<summary>olmOCR-bench and opendataloader-bench details</summary>

The upstream harnesses have no LiteParse runner that writes markdown. Thus the outputs come from
`lit parse --format markdown --no-ocr`. The `main` results agree with the numbers in the README
(opendataloader overall 0.886). The olmOCR maths categories need a browser to render, and they
give 0% for every tool. Thus they count as 0, as in the README.

- olmOCR-bench tables: 9 table tests now pass. For example, group headers span their
  sub-columns ("Unsentenced" next to "Total"). 2 table tests fail only with this PR. In both,
  the `main` output and the output of this PR are wrong at the same place. On
  `31d7e5e5…_pg162`, the test heading is a section label. On `f850354f…_pg5`, three tables share
  one grid.
- olmOCR-bench headers: 2 tests look for the phrase "Kontrollierte Produktströme -" to be
  absent. Both outputs keep the running header. `main` cuts the phrase into two cells, so the
  test does not find it.
- opendataloader-bench: one document loses (`01030000000150`). `main` also cuts its "Competence
  Statement" row.

</details>

## Known limitations

- **Boxes above a table** (a `main` bug, not changed here). Small boxes above a table can share
  the border x of the table. Then the title and the form text between them become table rows.
  90 of 1,753 table pages have this layout. A separate PR can fix it in
  `split_component_at_grid_gaps`.
- **Form grids that are wrong on `main` too.** On 8 form pages, `main` and this PR are both wrong
  at the same field, in different ways. For example, a span can cross a box edge that is not a
  grid boundary.
- **The issue layout.** The body under the framed header in the issue PDF is now in reading
  order, but it is one spanning cell. It does not become headings and paragraphs.
- **Bindings** (a gap on `main` too, not changed here). The Node.js, Python and WASM layout types
  have no `colspan`, `rowspan` or `header_rows`. A `merged_table` block from these packages has
  rows of different lengths and no span data. This PR makes such blocks more frequent. The
  extraction guide now tells this. A separate PR can add the fields to the three bindings.

## Tests

- `crates/liteparse/tests/ruled_colspan.rs` adds 23 tests. Each test builds a synthetic PDF in
  code. The tests cover these cases:
  - Section rows in four drawing styles, and a first section row that stays in the table.
  - The issue frame, partial merges, and header-only dividers.
  - Text runs across drawn rules, and a joined cell run under header-only dividers.
  - A spanning label beside separate values, and a spanning label that stops at a cell with
    text.
  - Numbers aligned in columns, two joined-run cases, a wide value beside an empty column, and a
    year label over a value and its "%" column.
  - Repeated group headers, a merged note row under data rows, and a header text run over
    narrow columns.
  - A caption over all columns, a short title over all columns, a title above a repeated
    header, and a form row under a title that stays a body row.
  - Two group labels with one empty cell between them, and a short row with drawn rules.
- `table_fix.rs` adds one unit test: a merged table without spans goes back to a plain table.
- `tables.rs` adds three unit tests: the digit-group pair, the year label, and the number forms
  of a word.
- Each new test fails without its fix.
- `cargo fmt --all -- --check` passes. `cargo clippy --all-targets` gives no new warnings.
  `cargo check --workspace --all-targets` passes. `liteparse-wasm` compiles for
  `wasm32-unknown-unknown`.
- All other tests pass, except 3 tests that convert a `.doc` file. These tests need LibreOffice,
  and the test machine does not have it.

## Checklist

- [x] The PR has one focused change: ruled-table cells that span columns.
- [x] `cargo fmt --all -- --check` and `cargo clippy --all-targets` pass.
- [x] New tests cover the new behaviour, with synthetic PDFs of the issue layout.
- [x] The extraction guide (`docs/.../guides/extraction.mdx`) gives the `merged_table` block kind and its fields.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
