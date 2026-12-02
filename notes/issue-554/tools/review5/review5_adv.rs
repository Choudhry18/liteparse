//! Synthetic PDFs for ruled-table rows that span columns because a vertical
//! rule stops (issue 554). Each control is a case that a simpler rule breaks:
//! a merge on crossing text alone splits nothing correctly when the rule is
//! drawn, and a merge on missing rules alone destroys open-bodied tables.
use liteparse::types::PdfInput;
use liteparse::{LiteParse, LiteParseConfig, OutputFormat};

const PAGE_H: f32 = 842.0;
/// Column boundaries, the same as in the PDFs attached to the issue.
const XS: [f32; 4] = [57.0, 190.0, 400.0, 538.0];
const GRID_TOP: f32 = 100.0;
const PITCH: f32 = 22.0;

/// A one-page PDF built from drawing operations. All coordinates use a
/// top-left origin. The builder flips y for the content stream.
struct Page {
    ops: String,
}

impl Page {
    fn new() -> Self {
        Page {
            ops: String::from("0.5 w\n"),
        }
    }

    fn line(&mut self, x1: f32, y1: f32, x2: f32, y2: f32) {
        self.ops += &format!("{x1} {} m {x2} {} l S\n", PAGE_H - y1, PAGE_H - y2);
    }

    fn rect(&mut self, x0: f32, y0: f32, x1: f32, y1: f32) {
        self.ops += &format!("{x0} {} {} {} re S\n", PAGE_H - y1, x1 - x0, y1 - y0);
    }

    fn text(&mut self, x: f32, baseline: f32, s: &str, bold: bool) {
        let font = if bold { "F2" } else { "F1" };
        self.ops += &format!(
            "BT /{font} 10 Tf {x} {} Td ({s}) Tj ET\n",
            PAGE_H - baseline
        );
    }

    fn pdf(self) -> Vec<u8> {
        let objects = [
            "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
            "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_string(),
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /Font << /F1 4 0 R /F2 5 0 R >> >> /Contents 6 0 R >>".to_string(),
            "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_string(),
            "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold >>".to_string(),
            format!("<< /Length {} >>\nstream\n{}\nendstream", self.ops.len(), self.ops),
        ];
        let mut data = b"%PDF-1.7\n".to_vec();
        let mut offsets = Vec::new();
        for (i, object) in objects.iter().enumerate() {
            offsets.push(data.len());
            data.extend_from_slice(format!("{} 0 obj\n{object}\nendobj\n", i + 1).as_bytes());
        }
        let xref = data.len();
        data.extend_from_slice(
            format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).as_bytes(),
        );
        for offset in offsets {
            data.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
        }
        data.extend_from_slice(
            format!(
                "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
                objects.len() + 1
            )
            .as_bytes(),
        );
        data
    }
}

async fn parse(page: Page) -> liteparse::ParseResult {
    LiteParse::new(LiteParseConfig {
        ocr_enabled: false,
        output_format: OutputFormat::Markdown,
        extract_blocks: true,
        quiet: true,
        ..LiteParseConfig::default()
    })
    .parse_input(PdfInput::Bytes(page.pdf()))
    .await
    .unwrap()
}

fn markdown(result: &liteparse::ParseResult) -> &str {
    &result.pages[0].markdown
}

/// The rows of a 3-column grid. `None` is a row whose text spans the grid.
type Rows<'a> = &'a [Option<[&'a str; 3]>];

const SECTION_ROWS: Rows = &[
    Some(["Item", "Description", "Amount"]),
    Some(["A-100", "Steel bracket", "12.50"]),
    Some(["A-200", "Copper fitting", "8.75"]),
    None,
    Some(["B-100", "Brass valve", "31.00"]),
    Some(["B-200", "Rubber seal", "2.10"]),
];
const SECTION_TEXT: &str = "Group B: parts that ship from the second warehouse, priced in euro";

fn row_y(r: usize) -> (f32, f32) {
    let y0 = GRID_TOP + PITCH * r as f32;
    (y0, y0 + PITCH)
}

fn grid_text(p: &mut Page, rows: Rows, spanning_text: &str) {
    for (r, row) in rows.iter().enumerate() {
        let baseline = row_y(r).0 + 15.0;
        match row {
            None => p.text(XS[0] + 6.0, baseline, spanning_text, false),
            Some(cells) => {
                for (x, s) in XS.iter().zip(cells) {
                    p.text(x + 6.0, baseline, s, r == 0);
                }
            }
        }
    }
}

fn grid_hlines_and_frame(p: &mut Page, n_rows: usize) {
    for r in 0..=n_rows {
        let y = row_y(r).0;
        p.line(XS[0], y, XS[3], y);
    }
    let bottom = row_y(n_rows).0;
    p.line(XS[0], GRID_TOP, XS[0], bottom);
    p.line(XS[3], GRID_TOP, XS[3], bottom);
}

#[derive(Debug, Clone, Copy)]
enum Style {
    /// Each interior rule is drawn one row at a time.
    PerRowSegments,
    /// Each cell is a stroked rect. The spanning row is one wide rect.
    CellRects,
    /// Each interior rule is two long strokes, broken only at the spanning row.
    /// Clustering same-x segments fills that gap, so only raw segments show it.
    TwoLongStrokes,
    /// Per-row segments inset 1.5pt from each horizontal rule.
    InsetSegments,
}


/// A 5-column ruled table. The interior rules are drawn only in the rows in
/// `ruled_rows`. An empty string leaves the cell empty.
fn five_column_table(rows: &[[&str; 5]], ruled_rows: &[usize]) -> Page {
    const X5: [f32; 6] = [57.0, 150.0, 250.0, 340.0, 430.0, 520.0];
    let mut p = Page::new();
    let n = rows.len();
    for r in 0..=n {
        p.line(X5[0], row_y(r).0, X5[5], row_y(r).0);
    }
    p.line(X5[0], GRID_TOP, X5[0], row_y(n).0);
    p.line(X5[5], GRID_TOP, X5[5], row_y(n).0);
    for &r in ruled_rows {
        let (y0, y1) = row_y(r);
        for x in &X5[1..5] {
            p.line(*x, y0, *x, y1);
        }
    }
    for (r, row) in rows.iter().enumerate() {
        for (c, s) in row.iter().enumerate().filter(|(_, s)| !s.is_empty()) {
            p.text(X5[c] + 4.0, row_y(r).0 + 15.0, s, r == 0);
        }
    }
    p
}


fn show(name: &str, result: &liteparse::ParseResult) {
    eprintln!("===== {name}\n{}\n", markdown(result));
    if let Some(blocks) = result.pages[0].blocks.as_ref() {
        for b in blocks.iter().filter(|b| b.kind.contains("table")) {
            eprintln!("  kind={} header_rows={:?}", b.kind, b.header_rows);
        }
    }
}

/// Custom grid: `xs` column edges, rows ruled in `ruled_rows` at the
/// interior edges in `interior` (indices into xs).
fn grid(xs: &[f32], n: usize, ruled_rows: &[usize]) -> Page {
    let mut p = Page::new();
    let last = xs.len() - 1;
    for r in 0..=n {
        p.line(xs[0], row_y(r).0, xs[last], row_y(r).0);
    }
    p.line(xs[0], GRID_TOP, xs[0], row_y(n).0);
    p.line(xs[last], GRID_TOP, xs[last], row_y(n).0);
    for &r in ruled_rows {
        let (y0, y1) = row_y(r);
        for x in &xs[1..last] {
            p.line(*x, y0, *x, y1);
        }
    }
    p
}

#[tokio::test]
async fn adv_short_title_over_year_header() {
    let rows = [
        ["", "", "", "", ""],
        ["Class", "2023", "2024", "2025", "2026"],
        ["A", "1", "2", "3", "4"],
        ["B", "5", "6", "7", "8"],
        ["C", "9", "10", "11", "12"],
    ];
    let mut p = five_column_table(&rows, &[1, 2, 3, 4]);
    p.text(225.0, row_y(0).0 + 15.0, "Premium Rates", false);
    show("short title over year header", &dump("short_title_over_year_header", p).await);
}

#[tokio::test]
async fn adv_growth_left_moves_text_to_col0() {
    let rows = [
        ["Item", "Desc", "Q1", "Q2", "Q3"],
        ["A", "Widget", "1", "2", "3"],
        ["", "", "", "", ""],
        ["B", "Gadget", "4", "5", "6"],
        ["C", "Gizmo", "7", "8", "9"],
    ];
    let mut p = five_column_table(&rows, &[0, 1, 3, 4]);
    p.text(154.0, row_y(2).0 + 15.0, "continued: small widgets too", false);
    show("growth left", &dump("growth_left", p).await);
}

#[tokio::test]
async fn adv_wide_value_overflows_into_empty_note_column() {
    const X: [f32; 6] = [57.0, 200.0, 230.0, 300.0, 370.0, 440.0];
    let rows: [[&str; 5]; 5] = [
        ["Item", "Note", "2023", "2022", "2021"],
        ["Revenue", "1", "1,000", "900", "800"],
        ["Costs", "2", "(400)", "(350)", "(300)"],
        ["Grand total", "", "", "", ""],
        ["Tax", "3", "10", "9", "8"],
    ];
    let mut p = grid(&X, rows.len(), &[0]);
    for (r, row) in rows.iter().enumerate() {
        let baseline = row_y(r).0 + 15.0;
        for (c, s) in row.iter().enumerate().filter(|(_, s)| !s.is_empty()) {
            if c >= 2 {
                // right-aligned, approx 5.56pt per char in Helvetica 10pt
                let w = s.len() as f32 * 5.56;
                p.text(X[c + 1] - 4.0 - w, baseline, s, r == 0);
            } else {
                p.text(X[c] + 4.0, baseline, s, r == 0);
            }
        }
    }
    // a wide value in the 2023 column that runs left into the empty Note cell
    let s = "(1,234,567,890)";
    let w = s.len() as f32 * 5.56;
    p.text(X[3] - 4.0 - w, row_y(3).0 + 15.0, s, false);
    p.text(X[4] - 4.0 - 5.0 * 5.56, row_y(3).0 + 15.0, "1,000", false);
    p.text(X[5] - 4.0 - 3.0 * 5.56, row_y(3).0 + 15.0, "900", false);
    show("wide value overflow", &dump("wide_value_overflow", p).await);
}

#[tokio::test]
async fn adv_currency_sign_after_value() {
    // label | $ | value | $ | value
    const X: [f32; 6] = [57.0, 200.0, 210.0, 290.0, 300.0, 380.0];
    let mut p = grid(&X, 5, &[0]);
    let b = |r: usize| row_y(r).0 + 15.0;
    p.text(61.0, b(0), "Item", true);
    p.text(230.0, b(0), "2024", true);
    p.text(320.0, b(0), "2023", true);
    for (r, label, v1, v2) in [(1, "Cash", "10", "20"), (2, "Debt", "30", "40"), (3, "Other", "50", "60")] {
        p.text(61.0, b(r), label, false);
        p.text(201.0, b(r), "$", false);
        p.text(288.0 - v1.len() as f32 * 5.56, b(r), v1, false);
        p.text(291.0, b(r), "$", false);
        p.text(378.0 - v2.len() as f32 * 5.56, b(r), v2, false);
    }
    p.text(61.0, b(4), "Balance", false);
    p.text(201.0, b(4), "$", false);
    // one run: "(1) $" with the word space on the boundary at x = 290
    p.text(289.0 - 3.0 * 5.56 + 0.5, b(4), "(1) $", false);
    p.text(378.0 - 3.0 * 5.56, b(4), "343", false);
    show("currency after value", &dump("currency_after_value", p).await);
}

#[tokio::test]
async fn adv_footnote_row_at_bottom() {
    let rows = [
        ["Item", "Note", "2023", "2022", "2021"],
        ["Revenue", "1", "100", "90", "80"],
        ["Costs", "2", "40", "35", "30"],
        ["", "", "", "", ""],
    ];
    let mut p = five_column_table(&rows, &[0, 1, 2]);
    p.text(61.0, row_y(3).0 + 15.0, "* Restated for the change in accounting policy", false);
    show("footnote at bottom", &dump("footnote_at_bottom", p).await);
}

#[tokio::test]
async fn adv_left_title_with_year_header_and_sections() {
    let rows = [
        ["", "", "", "", ""],
        ["", "2023", "2024", "2025", "2026"],
        ["", "", "", "", ""],
        ["Cash", "1", "2", "3", "4"],
        ["", "", "", "", ""],
        ["Debt", "9", "10", "11", "12"],
    ];
    let mut p = five_column_table(&rows, &[1, 3, 5]);
    p.text(61.0, row_y(0).0 + 15.0, "Balance sheet of the company (in thousands)", false);
    p.text(61.0, row_y(2).0 + 15.0, "Assets of the company held at the year end", false);
    p.text(61.0, row_y(4).0 + 15.0, "Liabilities of the company held at the year end", false);
    show("title + years + sections", &dump("title_plus_years_plus_sections", p).await);
}

async fn dump(name: &str, page: Page) -> liteparse::ParseResult {
    let bytes = page.pdf();
    let dir = &format!("{}/review5/pdfs", std::env::var("S").expect("set S to the work directory"));
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(format!("{dir}/{name}.pdf"), &bytes).unwrap();
    LiteParse::new(LiteParseConfig {
        ocr_enabled: false,
        output_format: OutputFormat::Markdown,
        extract_blocks: true,
        quiet: true,
        ..LiteParseConfig::default()
    })
    .parse_input(PdfInput::Bytes(bytes))
    .await
    .unwrap()
}
