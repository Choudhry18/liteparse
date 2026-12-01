# fix(markdown): span ruled-table cells where a vertical rule stops (#554)

## Summary

This change fixes the scrambled reading order of issue #554. In a ruled table, a row can have
no vertical rule at a column boundary: a section row, a note row, a header label over two
columns, or a long body under a framed header. `main` cut the text of such a row at each column
boundary. The words went into different cells, and the row lost its reading order.

With this change, the row becomes one cell that spans the columns (`colspan`). On 2,353
ParseBench-2 table and form pages, 411 pages change. No word is lost on any of them.

- A ruled table with a spanning cell becomes a `Block::MergedTable` after the repeated-header
  split (`merge_spanned_tables`). So the markdown renders it as an HTML `<table>` with
  `colspan`, `table_fix` cleans it up through its span path, and `--extract-blocks` writes it
  as kind `merged_table`. It gets the clean-up and the underline and strike-through marks of
  `table_fix` in the same order as other tables. When the clean-up leaves no span, the table
  goes back to a plain table.
- Some tables without a spanning cell also change: the item test of `lines_left_out` keeps
  lines that `main` lost, and a merge that a later step removes can leave a different cell
  split.
- Plain text and default `--format json` do not change. They are byte-identical on all 4,296
  ParseBench-2 PDFs.

## Strategy

The parser already has the drawn rules and the text positions. A row merges across a column
boundary only when the two signals agree:

1. **No drawn rule.** No vertical segment covers more than 20% of the row band at that
   boundary. The check uses the raw segments, because the clustered segments fill the gap
   that a spanning row leaves.
2. **The text runs across the boundary.** A span crosses the boundary by 3pt on each side, and a
   word box covers the boundary, or the gap at the boundary is less than half the font height.

A merged cell then grows into the empty cells next to it, up to the next drawn rule. Its text
stays in reading order in the first cell of the group.

## Safeguards against regressions

Each rule below comes from a regression that we found on ParseBench or in a review:

| Rule | It prevents |
|---|---|
| **The build without merges decides if a grid is a table.** This is the same decision as on `main`. The prose test, the 70% text test, and the filled-cell comparison with a borderless run also read the build without merges. The merges only change how an accepted table reads. | Tables that disappear, decorative page frames that become tables, and a frame around a whole form that wins against the real table (`japan--11_ISA_COE--p1`). |
| **Split evidence.** No merge when one line of the row has separate text on both sides of the boundary. | Two header lines in one ruled row that join (`Change at Minimum Change at Maximum % %`). |
| **Gap test.** Text near a boundary is not enough: a word must cover it, or the gap must be small. | Separate amounts that join (`$ (32,766) $ (16,634)` on USPS 10-K p49). |
| **Number guard.** A merge is cancelled when it joins two separate numbers that each align with numbers in other rows. A digit-group space (`10 000`) stays one number. | Values from different columns in one cell (`533,324,048 533,324,046 ...`). |
| **Values stay in one column.** A merge that holds only numbers and currency signs is cancelled, unless drawn rules close it on both sides. A year label ("2023", "2024(1)(5)") is not a value. | A value spread over empty columns (`$ 21.3` over 5 columns on JNPR p82), and a value joined to the next currency sign (`$ (1) $` on Victoria's Secret 10-K p55). |
| **Joined-run guard.** A merge is cancelled when the boundary falls in the gap between two words, one word is a number that aligns with numbers in other rows, and the other word aligns with a one-column value in 2 other rows. | A label that runs into its value cell (`Accounts receivable, net 1,234`). |
| **Growth stops at text.** A merged cell grows only into empty cells. An empty cell that two merged cells reach goes to neither. | Labels joined through empty cells (`All Sectors` plus four sector labels; "Current Factor Amt" and "Proposed Factor Amt" on `dense_table_157`). |
| **Short rows keep their rules.** The band of a row loses a margin of at most a quarter of the row height. | A row under 6pt where no drawn rule counted (`dense_table_157`). |
| **Lines outside the grid make no merge.** | Empty spanning cells from text that starts left of the grid. |

## Header passes

Merges change what the header passes see. These rules keep the header correct:

- A row with text only in spanning cells is a group-label row. It folds into the header below
  ("North America" over "Revenue | Units" gives "North America Revenue").
- When a table repeats its header, the group-label row above the repeat moves with it.
- A merged note row is not a data row. Before, a note row at the bottom made all data rows into
  one header (Coca-Cola 10-K p48).
- The bottom header row takes the split cells when its band has a merged cell, because one text
  run can hold several labels ("Starter Growth Scale"). A band without merges reads as on
  `main`.
- A label covers all columns of its group only when drawn rules bound the group.
- A row more than 3 times the median row height is a paragraph, not a group label (a 10-K
  cover page inside a grid).
- A line stays with the table only when a cell holds its source text. Before, a repeated word
  in a folded header could make a line below the table look taken, and the line was lost.
- A row at the top of the table with one cell over all columns is a title, not a group label.
  When a section row comes lower in the grid, the top row is the first section row, and it
  stays in the table. A full-width row at the bottom is a note, not a section row. The column
  labels under a title stay header rows when each column holds its own label.
  It stays out of the header fold, so it is not copied into each column label ("CANTEEN ROSTER
  ... Tue 26th"). A caption runs along the table (60% of its width or more, or it starts at the
  left edge), and it prints as a paragraph above the table. This also applies to the tables of
  the global ruled pass. A short title in the middle stays in
  the table as one header cell over all columns ("Average Annual Premium*").

## Benchmark results

All runs use one `main` binary (`4730ebd`) and one binary of this PR, with `--no-ocr`.

| Benchmark | Score | main | this PR | Change |
|---|---|---|---|---|
| ParseBench-2 (4,317 pages) | Official overall | 0.4673 | 0.4715 | **+0.0042** |
| olmOCR-bench (1,403 pages) | Table tests passed | 536 / 1,022 | 543 / 1,022 | **+7** (9 gained, 2 lost) |
| olmOCR-bench | Headers and footers | 427 / 760 | 425 / 760 | -2 |
| olmOCR-bench | The other 4 categories | | | the same |
| opendataloader-bench (200 docs) | Overall | 0.8867 | 0.8866 | -0.0001 |
| opendataloader-bench | Table structure (TEDS) | 0.8230 | 0.8201 | -0.0029 (1 doc) |

### ParseBench-2

| Dimension | main | this PR | Change |
|---|---|---|---|
| Tables | 0.3592 | 0.3763 | +0.0171 |
| Forms | 0.7170 | 0.7240 | +0.0070 |
| Text | 0.5495 | 0.5499 | +0.0004 |
| Formatting | 0.6866 | 0.6873 | +0.0007 |
| Layout | 0.4806 | 0.4805 | -0.0000 |
| Charts | 0.0108 | 0.0109 | +0.0001 |
| **Overall** | **0.4673** | **0.4715** | **+0.0042** |

The score is `table_next` for tables and `forms_v2` for forms. The "all pages" columns are the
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
| `forms` | 500 | 0.6930 | 0.7005 | +0.0075 [+0.0049, +0.0105] | 53 / 5 |
| `fillable_forms` | 100 | 0.8849 | 0.8882 | +0.0033 [+0.0010, +0.0064] | 10 / 1 |
| `strikeout` | 128 | | | +0.0106 | 3 / 0 |
| `underline` | 125 | | | 0.0000 | 0 / 0 |
| `text`, `charts`, `layout`, `headings` | 1,711 | | | about 0 | |

**Note:** the development used ParseBench-2 to find regressions. Thus these subsets are not a
clean held-out test. olmOCR-bench and opendataloader-bench were used for the title rule and for
the checks after the rebase.

### olmOCR-bench and opendataloader-bench

The upstream harnesses have no LiteParse runner that writes markdown, so the outputs come from
`lit parse --format markdown --no-ocr`. The `main` results match the numbers in the README
(opendataloader overall 0.886). The olmOCR maths categories need a browser to render and give 0%
for every tool, so they count as 0, as in the README.

- olmOCR-bench: 9 table tests now pass, for example because group headers span their
  sub-columns ("Unsentenced" next to "Total"). Of the 2 table tests that fail only with this
  PR, both outputs are wrong at the same place (`31d7e5e5…_pg162`: the test heading is a
  section label; `f850354f…_pg5`: three tables share one grid). The 2 header tests that fail
  look for the phrase "Kontrollierte Produktströme -" to be absent. Both outputs keep the
  running header; `main` cuts the phrase into two cells, so the test does not find it.
- opendataloader-bench: one document loses (`01030000000150`, where `main` also cuts the
  "Competence Statement" row).

**Speed:** on 300 random table and form pages, the total time goes up by about 3% (1.39 s to
1.43 s, the median of 3 rounds). That is about 0.15 ms per page. Most of it is the second build
of a table that has a merge.

## Losses that come from the measurement

**The answer keys.** The ParseBench README says that the v1 pages (the `tables` subset) are
human-verified. For the ParseBench-2 subsets, the dataset gives review tags only in
`dense_tables`: 17 of 373 pages have `gt_reviewed`, and 281 have only `gt_draft`. The other
subsets have no review tag.

We compared each ParseBench page that scores lower with an image of the page. Of the 24 pages,
18 read better with this PR, 4 are neutral, and 2 are wrong on `main` too. None reads worse.
On the 18 pages, the score drop comes from how the scorer reads the output:

- **Side-by-side tables** (`dense_table_289`, `dense_table_290`: 0.93 to 0; `dense_table_041`).
  The page has three tax tables side by side. Both `main` and this PR give one wide table. The
  scorer splits the pipe table of `main` into three, but it does not split the HTML table. It
  then reports 178 rows as missing. These three pages give a total drop of 2.26 (the sum of the
  per-page drops), the largest part of the table losses.
- **Folded headers.** On `dense_table_313`, the reference has "Component" over columns A to M.
  This PR gives the folded header "Component A ... Component M", and `main` gives "Component"
  over two columns only. The score goes from 1.00 to 0.95. On `64a4c79de95f6871_p8`, the
  reference has "Coverage: Bodily Injury" over 3 columns, the same as this PR, and the score
  goes down.
- **Whole cells read as extra values (forms).** A caption that is now one cell can hold printed
  text that the scorer reads as an invented value (REFUND on `740-2025__p3`, "( 7 )" on a
  Mexico form).
- **Titles and captions** (`us--44_N-600--p11`, `GBFR22-value-creation-model_p1`). A caption now
  prints whole above the table, and the cells are whole. The score goes down by 0.03.

## Known limitations

- **Boxes above a table** (a `main` bug, not changed here). Small boxes above a table can share
  the table's border x. Then the title and form text between them become table rows. 90 of
  1,753 table pages have this layout. A separate PR can fix it in
  `split_component_at_grid_gaps`.
- **Form grids that are wrong on `main` too.** On 8 form pages, `main` and this PR are both
  wrong at the same field, in different ways. For example, a span can cross a box edge that is
  not a grid boundary.

- **The issue layout.** The body under the framed header in the issue PDF is now in reading
  order, but it is one spanning cell. It does not become headings and paragraphs.

## Tests

- 20 synthetic-PDF tests in `crates/liteparse/tests/ruled_colspan.rs`, and a unit test in
  `table_fix.rs`. They cover four drawing
  styles of section rows, the issue frame, partial merges, header-only dividers, text runs
  across drawn rules, aligned numbers, repeated group headers, a merged note row under data
  rows, a header text run over narrow columns, a caption over all columns, a short title over
  all columns, a title above a repeated header, section rows, two joined-run cases, a wide
  value beside an empty column, and a year label over a value and its "%" column. Each new
  test fails without its fix.
- `cargo fmt` is clean. `cargo clippy` gives no new warnings. `cargo check --workspace
  --all-targets` passes, and `liteparse-wasm` compiles for `wasm32-unknown-unknown`.
- All other tests pass, except 3 tests that convert a `.doc` file. They need LibreOffice,
  and the test machine does not have it.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
