# Issue 554: the rules of the pull request, compared with `main`

This file gives each rule that the pull request adds or changes, compared with upstream `main`
`4730ebd`. It is correct for r13 (the squashed commit `71fb663` on the PR branch). r13 is r11 plus the Smart-mode rule in section 4. Each rule was checked
against `gyat diff 4730ebd..be899ca`. All paths are in `crates/liteparse/src/markdown_layout/`.
`NOTES.md` section 2 gives the older v11 list, and section 6 gives the history of each rule.

On `main`, `assign_cells` cuts the text of a ruled-table row at each column boundary. It does
this also where the PDF draws no vertical rule. The pull request adds one new step, the merge
detection. It also adds guards that cancel bad merges, and it changes the steps that read
merged cells.

## 1. Merge detection: `colspan_mask` (new, `tables.rs`)

A boundary `xs[c]` in row `r` merges only when all of these conditions are true:

| # | Rule | Detail |
|---|---|---|
| 1 | No drawn rule in the row | The raw vertical segments near the boundary cover less than 20% of the row band (`COLSPAN_MIN_RULE_COVERAGE`). The function reads the raw segments, because the clustered segments fill the gap that a spanning row leaves. |
| 1a | Row band margin | The band is the row minus a margin at the top and at the bottom. The margin is `min(TABLE_CROSS_TOLERANCE_PT, 0.25 × row height)`. Thus a row under 6pt keeps a band (`dense_table_157`). |
| 2 | The text crosses the boundary | A span goes 3pt past the boundary on each side (`STRADDLE_MARGIN_PT`). |
| 3 | The text flows across the boundary | `text_flows_across`: a word box covers the boundary, or the gap at the boundary is less than half the font height. A run that PDFium joined from two cells (`$ (32,766)   $ (16,634)`) does not merge. Without word boxes, the words come from the character positions in the span. |
| 4 | No split evidence | No line of the row has separate text on both sides of the boundary. Two header lines in one ruled row do not merge. |
| 4a | Overflow is split evidence | A span that crosses a boundary, with another span of the line in its columns after a gap of 1.5 font heights or more (`OVERFLOW_GAP_EM`), is the overflow of one cell ("Meiosis" beside "Mitosis"). |
| 5 | Lines outside the grid make no merge | A line that goes more than 6pt past the left or right edge of the grid makes no merge (`GRID_X_SLACK_PT`). |
| - | Early stop | When no text crosses a boundary, the function stops before it reads the vertical segments. Most grids stop here. |

**Growth.** Each merged group grows across unruled boundaries into the empty cells next to it.
The growth stops at the first cell with text. An empty cell that two groups reach goes to
neither group. Thus two labels do not join through the empty cells between them
(`dense_table_157`).

**Ruled groups.** A merged group with a drawn rule (or the grid edge) on its left and on its
right gets the mark `ruled_group`, when it does not cover all columns. The header fold uses
this mark (section 5).

## 2. Guards that cancel a merge: `unmerge_glued_numbers` (new, `tables.rs`)

These guards run after the growth. Each guard cancels the full group.

| Guard | Rule | It prevents |
|---|---|---|
| Number guard | Two neighbouring numbers on one line, and each number aligns with a number in another row. "Align" means that the left or the right edges agree within 2.5pt. | `533,324,048 533,324,046` in one cell |
| Digit-group pair | `is_digit_group_pair`: "10 000" stays one number. The gap is at most half the font size, the left part has 1 to 3 digits, and the right part has exactly 3 digits. | A real number that the number guard cancels |
| Joined-run guard | A column boundary is in the gap between two words. One word is a number that aligns with numbers in other rows. The other word aligns with a one-column value in 2 or more other rows. Two plain words do not count. | `Accounts receivable, net 1,234`, `118 KR603001` |
| Currency sign | A lone `$`, `€`, `£` or `¥` goes with the number after it. The pair tests skip it. | False glue on `$ (32,766)` |
| Values stay in one column | A group that holds only numbers and currency signs is cancelled, unless drawn rules close it on both sides. | `$ 21.3` over 5 columns (JNPR p82), `$ (1) $` (Victoria's Secret p55) |
| Year label | `is_year_label`: a lone `19xx` or `20xx`, with an optional `(`, `*`, `†`, `‡` or `¹²³` after it, is a label, not a value. | A cancelled "2023" over its value and "%" columns (Coca-Cola p39, Allianz p56) |

## 3. Text placement: `assign_cells` (changed, `tables.rs`)

- The text of a merged group goes into the first cell of the group, in reading order. The other
  cells get `covered = true`. The box of the first cell grows to cover the group.
- The `repl` grid still receives the text in each covered column, and `row_alpha_spanner` is
  set as on `main`. The header fold needs both.
- A merged group without text stays as plain cells. Its lines stopped at the running prose, or
  went past the grid edge.

## 4. Table decision: `build_ruled_table_from` (changed, `tables.rs`)

- The build without merges decides if a grid becomes a table, the same as on `main`. A grid
  with merges is built two times. The merges change only how an accepted table reads.
- The merged build skips the density gate, because covered cells are empty by design. When the
  merged build fails another gate, the function uses the build without merges.
- The prose test (`table_block_is_prose`) and the text-kept test (`TABLE_MIN_TEXT_KEPT`, 70%)
  read the build without merges. When one of them fails, the function returns the build
  without merges, and the classifier drops it as on `main`.
- (r13) In Smart mode (a layout model is present), the classifier tests the ruled runs for prose
  again. A run with merges (`filled_without_merges` is `Some`) skips that test, because its
  build without merges passed it.
- `merge_table_runs` compares the ruled run and the borderless run with the filled-cell count
  of the build without merges (`TableRun::filled_without_merges`). Without this rule, merges
  changed the detector that won (`japan--11_ISA_COE--p1`).

## 5. Header passes (changed, `tables.rs`)

- `HeaderLayout` (new) gives a fill value to each row. A covered cell counts as filled when its
  group holds text.
- A row with text only in spanning cells is a group-label row ("North America" over
  "Revenue | Units"). Its fill is 0, so it never ends the header band, and it folds into the
  header below. A row more than 3 times the median row height holds a paragraph, not a group
  label (`GROUP_LABEL_MAX_HEIGHT`).
- `merge_stacked_header` does not apply its height test to group-label rows. It does not fold
  when its anchor row has a merged cell, because a merged note row is not a data row
  (`Coca Cola 10-k_page48`).
- In `flatten_header_band`, a cell of a ruled group gives the group label to each column of the
  group ("Six Liability PMF's" over 4 columns).
- In `flatten_header_band`, when the band has a merged cell, the bottom row reads the split
  grid outside the merges, not `repl` ("Starter Growth Scale", `dense_table_074`). A band
  without merges reads as on `main`.

## 6. Title rows and captions: `take_title_rows` (new, `tables.rs`)

- A title row is a row at the top of the grid with one cell over all columns. Empty rows in
  that run go with it. The titles stay out of the header fold, so the fold does not copy them
  into each column label ("CANTEEN ROSTER ... Tue 26th"). Nothing changes when fewer than 2
  rows stay below the titles.
- A caption covers 60% or more of the table width, or it starts within 5% of the left edge
  (`CAPTION_MIN_WIDTH`, `CAPTION_LEFT_EDGE`). A caption prints as a paragraph above the table.
  The global ruled pass also prints its captions above the table (`classify.rs`).
- A short title in the middle stays in the table as one header cell over all columns
  ("Average Annual Premium*").
- When a full-width row lower in the grid has a row of cells below it, the top row is the
  first section row. It is not a caption, and it stays in the table. A full-width row at the
  bottom is a note, and it does not count (olmOCR `2d071f…_pg8`).
- The column labels under a title stay header rows (`<th>`, `Cell::header`) only when
  `is_column_label_row` is true. That test needs text in `TABLE_ROW_MIN_FILL` of the columns,
  no covered cell, words in half the cells or more, and no value. Other rows go back to the
  body, so form rows do not become header rows (`c48887f5bb895ac2_p8`). When the table has no
  other header, the first body row can become the header with the same test.

## 7. Repeated-header split (changed, `blocks.rs`)

- `is_group_label_row`: a row with covered cells, where each filled cell after the first column
  spans columns. It moves with the repeated header row below it, the same as a title row.
- `fold_group_header`: a part that starts with a group-label row and its column header gets
  one folded header row ("Current Base Rates F.R").

## 8. Output and clean-up order (changed)

- `Cell` has three new fields. JSON writes `covered` only when it is true. `header` and
  `deferred_fix` are internal, and JSON does not write them.
- A table with covered cells skips `fix_block` and the underline and strike-through marks in
  `classify.rs` (`has_covered_cells`, `defer_fix`). It keeps its column grid through the
  repeated-header split.
- `merge_spanned_tables` (new, `table_fix.rs`, called from `stages.rs`) runs after the split.
  It changes each such table into `Block::MergedTable` with `colspan`. Then it applies the
  clean-up and then the marks, in the same order as for other tables. Markdown shows the table
  as an HTML `<table>`, and `--extract-blocks` writes it as kind `merged_table`.
- `unspan_plain_table`: when the clean-up leaves no span and at most one header row, the table
  goes back to `Block::Table`, and it renders as on `main`.
- A part of a split table without covered cells gets the clean-up and the marks through
  `Cell::deferred_fix` (the underline on `uk N5 p2`).
- `table_span_rows` (`blocks.rs`) counts the title row and the leading `Cell::header` rows as
  header rows of the merged table.
- `layout.rs` gives a covered cell in a plain `table` as an empty cell without a box, and
  `colspan` on the first cell. After `merge_spanned_tables`, this path is only a fallback.

## 9. A change that also applies to tables without merges

- `lines_left_out` (`tables.rs`): when the cells record their source text items, a line stays
  with the table only when a cell holds one of its items. Before, a word that a folded header
  repeats ("Premium") made a line below the table look taken, and the line was lost
  (`4ef83fb72676cd65_p5`). Because of this rule, some pages without a spanning cell also change.

## 10. What does not change

- Plain text and the default `--format json` output do not change. They are byte-identical on
  4,296 ParseBench-2 PDFs.
- The grid detection, the rule clustering and the density gate of the build without merges do
  not change.
- A ruled table without text that crosses a boundary stops early in `colspan_mask`, and its
  cells are the same as on `main`. Rule 9 can still change its output.
