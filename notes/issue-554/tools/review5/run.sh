#!/bin/bash
S="${S:?set S to the work directory}"
f="$1"; sub=$(basename "$(dirname "$f")"); n=$(basename "$f" .pdf); n="${n// /_}"
$S/bin/lit-main2 parse "$f" --format markdown --no-ocr -q > "$S/review5/out/main/$sub--$n.md" 2>/dev/null
$S/bin/lit-r9 parse "$f" --format markdown --no-ocr -q > "$S/review5/out/br/$sub--$n.md" 2>/dev/null
