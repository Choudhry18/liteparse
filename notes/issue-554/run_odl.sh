#!/bin/bash
# Run opendataloader-bench for two lit binaries and print the scores.
# Usage: run_odl.sh <work dir> <name>=<lit binary> [<name>=<lit binary> ...]
# The work dir gets a clone of opendataloader-bench and a small Python env.
# The upstream LiteParse engine saves plain text, so this script writes
# `lit --format markdown --no-ocr` output itself, as the project's README numbers do.
set -euo pipefail
W=$1; shift
mkdir -p "$W"; cd "$W"
[ -d opendataloader-bench ] || git clone -q --depth 1 https://github.com/opendataloader-project/opendataloader-bench.git
[ -x odl-venv/bin/python ] || { uv venv -q --python 3.13 odl-venv; uv pip install -q --python odl-venv/bin/python apted beautifulsoup4 lxml rapidfuzz matplotlib; }
O="$W/opendataloader-bench"
for pair in "$@"; do
  name=${pair%%=*}; bin=${pair#*=}
  out="$O/prediction/lit_$name/markdown"; mkdir -p "$out"
  find "$O/pdfs" -name "*.pdf" -print0 | while IFS= read -r -d '' f; do
    printf '%s\0' "$f"
  done | BIN="$bin" OUTD="$out" xargs -0 -P 8 -n 1 sh -c '"$BIN" parse "$1" --format markdown --no-ocr -q > "$OUTD/$(basename "$1" .pdf).md" 2>/dev/null; exit 0' _
  (cd "$O" && "$W/odl-venv/bin/python" src/evaluator.py --engine "lit_$name" --log-level WARNING >/dev/null)
  python3 -c "import json,sys; d=json.load(open(sys.argv[1])); print(sys.argv[2], {k: round(v, 4) for k, v in d['metrics']['score'].items()})" "$O/prediction/lit_$name/evaluation.json" "$name"
done
