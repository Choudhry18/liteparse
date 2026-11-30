#!/bin/bash
# Run olmOCR-bench (without the two maths categories) for lit binaries.
# Usage: run_olm.sh <work dir> <name>=<lit binary> [<name>=<lit binary> ...]
# The maths tests need a Playwright browser, and LiteParse scores 0% there.
# The README average counts them as 0, so the overall score is (sum of 6 categories) / 8.
set -euo pipefail
W=$1; shift
HERE=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$W"; cd "$W"
[ -d olmocr ] || git clone -q --depth 1 https://github.com/allenai/olmocr.git
[ -x olm-venv/bin/python ] || { uv venv -q --python 3.12 olm-venv; uv pip install -q --python olm-venv/bin/python pypdf tqdm fuzzysearch rapidfuzz beautifulsoup4 numpy pillow playwright huggingface_hub; }
[ -d olmdata/bench_data/pdfs ] || olm-venv/bin/python -I -c "from huggingface_hub import snapshot_download; snapshot_download(repo_id='allenai/olmOCR-bench', repo_type='dataset', local_dir='$W/olmdata', max_workers=8)" > /dev/null 2>&1
B="$W/olmdata/bench_data"; M="$W/olm_nomath"; mkdir -p "$M"
for f in headers_footers long_tiny_text multi_column old_scans table_tests; do ln -sf "$B/$f.jsonl" "$M/$f.jsonl"; done
ln -sfn "$B/pdfs" "$M/pdfs"
for pair in "$@"; do
  name=${pair%%=*}; bin=${pair#*=}
  "$W/olm-venv/bin/python" -I "$HERE/olm_convert.py" "$bin" "$B/lit_$name" "$B" > /dev/null
  ln -sfn "$B/lit_$name" "$M/lit_$name"
  (cd "$W/olmocr" && "$W/olm-venv/bin/python" -m olmocr.bench.benchmark --dir "$M" --candidate "lit_$name" > "$W/olm_$name.log" 2>&1) || true
  echo "== $name"; sed -n '/Results by JSONL file:/,/^$/p' "$W/olm_$name.log"
done
