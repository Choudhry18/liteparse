"""Write lit markdown for each olmOCR-bench page, as <candidate>/<subdir>/<name>_pg<N>_repeat1.md.

Usage: olm_convert.py <lit binary> <candidate dir> <bench_data dir>
"""
import subprocess, sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from pypdf import PdfReader
binary, cand_dir, bench = Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3])
pdfs = sorted((bench / "pdfs").rglob("*.pdf"))
def work(pdf):
    rel = pdf.relative_to(bench / "pdfs")
    out_dir = cand_dir / rel.parent
    out_dir.mkdir(parents=True, exist_ok=True)
    try:
        n = len(PdfReader(str(pdf)).pages)
    except Exception:
        n = 1
    for page in range(1, n + 1):
        args = [str(binary), "parse", str(pdf), "--format", "markdown", "--no-ocr", "-q"]
        if n > 1:
            args += ["--target-pages", str(page)]
        md = subprocess.run(args, capture_output=True, text=True).stdout
        (out_dir / f"{pdf.stem}_pg{page}_repeat1.md").write_text(md)
    return n
with ThreadPoolExecutor(8) as ex:
    pages = sum(ex.map(work, pdfs))
print(len(pdfs), "pdfs,", pages, "pages")
