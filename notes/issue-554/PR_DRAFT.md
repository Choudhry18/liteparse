# fix(markdown): span ruled-table cells where a vertical rule stops (#554)

## Summary

This change fixes the scrambled reading order of issue #554. In a ruled table, a row can have
no vertical rule at a column boundary: a section row, a note row, a header label over two
columns, or a long body under a framed header. `main` cut the text of such a row at each column
boundary. The words went into different cells, and the row lost its reading order.

With this change, the row becomes one cell that spans the columns (`colspan`). Tables without
such a row give the same output as before.

- Markdown: a table with a spanning cell is an HTML `<table>` with `colspan`. Other tables stay
  pipe tables, the same as on `main`.
- `--extract-blocks` JSON: the block kind stays `"table"`, with one cell per column. The first
  cell of a span gets `colspan`. A covered cell is empty and has no box.
- Plain text and default `--format json` do not change. They were the same on all 1,753
  ParseBench-2 table pages.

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
| **The build without merges decides if a grid is a table.** This is the same decision as on `main`. The merges only change how an accepted table reads. | Tables that disappear, and decorative page frames that become tables. |
| **Split evidence.** No merge when one line of the row has separate text on both sides of the boundary. | Two header lines in one ruled row that join (`Change at Minimum Change at Maximum % %`). |
| **Gap test.** Text near a boundary is not enough: a word must cover it, or the gap must be small. | Separate amounts that join (`$ (32,766) $ (16,634)` on USPS 10-K p49). |
| **Number guard.** A merge is cancelled when it joins two separate numbers that each align with numbers in other rows. A digit-group space (`10 000`) stays one number. | Values from different columns in one cell (`533,324,048 533,324,046 ...`). |
| **Growth stops at text.** A merged cell grows only into empty cells. | Labels joined through an empty cell (`All Sectors` plus four sector labels). |
| **Lines outside the grid make no merge.** | Empty spanning cells from text that starts left of the grid. |

## Header passes

Merges change what the header passes see. These rules keep the header correct:

- A row with text only in spanning cells is a group-label row. It folds into the header below
  ("North America" over "Revenue | Units" gives "North America Revenue").
- When a table repeats its header, the group-label row above the repeat moves with it.
- A merged note row is not a data row. Before, a note row at the bottom made all data rows into
  one header (Coca-Cola 10-K p48).
- The bottom header row takes the split cells, because one text run can hold several labels
  ("Starter Growth Scale").
- A label covers all columns of its group only when drawn rules bound the group.
- A row more than 3 times the median row height is a paragraph, not a group label (a 10-K
  cover page inside a grid).
- A line stays with the table only when a cell holds its source text. Before, a repeated word
  in a folded header could make a line below the table look taken, and the line was lost.
- A row at the top of the table with one cell over all columns is a title, not a group label.
  It stays out of the header fold, so it is not copied into each column label ("CANTEEN ROSTER
  ... Tue 26th"). A caption runs along the table (60% of its width or more, or it starts at the
  left edge), and it prints as a paragraph above the table. A short title in the middle stays in
  the table as one header cell over all columns ("Average Annual Premium*").

## Benchmark results

All runs use one `main` binary (the base of this branch, `a684a4a`) and one binary of this PR,
with `--no-ocr`.

| Benchmark | Score | main | this PR | Change |
|---|---|---|---|---|
| ParseBench-2 (4,317 pages) | Official overall | 0.4643 | 0.4687 | **+0.0044** |
| olmOCR-bench (1,403 pages) | Table tests passed | 549 / 1,022 | 552 / 1,022 | **+3**, no new failures |
| olmOCR-bench | The other 5 categories | | | the same |
| opendataloader-bench (200 docs) | Overall | 0.8862 | 0.8860 | -0.0002 |
| opendataloader-bench | Table structure (TEDS) | 0.8277 | 0.8251 | -0.0026 (3 docs change) |

### ParseBench-2

| Dimension | main | this PR | Change |
|---|---|---|---|
| Tables | 0.3587 | 0.3762 | +0.0175 |
| Forms | 0.7174 | 0.7256 | +0.0082 |
| Text | 0.5509 | 0.5514 | +0.0005 |
| Layout | 0.4860 | 0.4861 | +0.0001 |
| Charts | 0.0107 | 0.0108 | +0.0001 |
| Formatting | 0.6622 | 0.6623 | +0.0000 |
| **Overall** | **0.4643** | **0.4687** | **+0.0044** |

The score is `table_next` for tables and `forms_v2` for forms. The "all pages" columns are the
official subset scores. For the 4 table subsets that are new in ParseBench-2, the change per
page uses only the pages that are not also in ParseBench v1. Each interval is a 95% bootstrap
interval of the mean change per page.

| Subset | Pages | main, all pages | this PR, all pages | Change per page | Better / worse |
|---|---|---|---|---|---|
| `complex_table_headers` | 149 | 0.0538 | 0.0558 | | |
| `financial_tables` | 319 | 0.2702 | 0.2822 | | |
| `insurance_filing_tables` | 412 | 0.3546 | 0.3834 | | |
| `dense_tables` | 373 | 0.4670 | 0.4716 | | |
| The 4 subsets above, pages not in v1 | 1,239 | | | +0.0143 [+0.0091, +0.0199] | 120 / 19 |
| `tables` (the ParseBench v1 pages) | 500 | 0.4310 | 0.4541 | +0.0231 [+0.0155, +0.0319] | 55 / 2 |
| `forms` | 500 | 0.6933 | 0.7023 | +0.0090 [+0.0055, +0.0130] | 49 / 6 |
| `fillable_forms` | 100 | 0.8860 | 0.8893 | +0.0033 [+0.0011, +0.0060] | 11 / 0 |
| `text`, `charts`, `layout`, `headings`, `strikeout`, `underline` | 1,943 | | | about 0 | |

**Note:** the development used ParseBench-2 to find regressions. Thus these subsets are not a
clean held-out test. olmOCR-bench and opendataloader-bench were not used during development,
except for the title rule, which came from the olmOCR-bench results.

### olmOCR-bench and opendataloader-bench

The upstream harnesses have no LiteParse runner that writes markdown, so the outputs come from
`lit parse --format markdown --no-ocr`. The `main` results match the numbers in the README
(opendataloader overall 0.886). The olmOCR maths categories need a browser to render and give 0%
for every tool, so they count as 0, as in the README.

- olmOCR-bench: 3 table tests now pass, because group headers span their sub-columns
  ("Unsentenced" next to "Total") and separate values become neighbours.
- opendataloader-bench: one document gains (`01030000000200`: TEDS 0.445 to 0.478, the
  header row is no longer mixed with the title). Two lose: `01030000000119` (see the known
  limitations) and `01030000000150`, where `main` also cuts the "Competence Statement" row.

**Speed:** on 240 random table and form pages, the total time goes up by about 1% (3.06 s to
3.11 s; a `main` against `main` run gives +0.5%). That is about 0.15 ms on a 12 ms page. Most
of it is the second build of a table that has a merge. Stress pages with 40,000 strokes take
the same time. This was measured before the title rule, which adds one pass over the top rows.

## Losses that come from the measurement

**The answer keys.** The ParseBench README says that the v1 pages (the `tables` subset) are
human-verified. For the ParseBench-2 subsets, the dataset gives review tags only in
`dense_tables`: 17 of 373 pages have `gt_reviewed`, and 281 have only `gt_draft`. The other
subsets have no review tag. Of the table pages that score lower with this PR, 8 are
`gt_draft` pages in `dense_tables`.

We compared each ParseBench page that scores lower with an image of the page. Of the 33 pages,
21 read better with this PR, 5 are neutral, 5 are wrong on `main` too, and 2 read worse (see
the known limitations). On the 21 pages, the score drop comes from how the scorer reads the
output:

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
- **Three pages read worse:**
  - `sampo-2026-08-13_page1` (0.035 to 0): the slide title takes the cell of the Q3/2024 column
    label.
  - `dense_table_443` (tracked changes, 0.001 to 0): the header fold changes the row count that
    `merge_continuation_rows` uses, so it joins separate rows.
  - opendataloader `01030000000119`: "Meiosis" starts 5pt left of a column line that the header
    row does not draw, so the two column headers "Mitosis" and "Meiosis" merge.
- **The issue layout.** The body under the framed header in the issue PDF is now in reading
  order, but it is one spanning cell. It does not become headings and paragraphs.

## Tests

- 14 synthetic-PDF tests in `crates/liteparse/tests/ruled_colspan.rs`. They cover four drawing
  styles of section rows, the issue frame, partial merges, header-only dividers, text runs
  across drawn rules, aligned numbers, repeated group headers, a merged note row under data
  rows, a header text run over narrow columns, a caption over all columns, and a short title over
  all columns. Each new header test fails without its fix.
- `cargo fmt` is clean. `cargo clippy` gives no new warnings.
- All other tests pass, except 3 tests that convert a `.doc` file. They need LibreOffice,
  and the test machine does not have it.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
