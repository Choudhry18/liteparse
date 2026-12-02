#!/bin/bash
S="${S:?set S to the work directory}"
f="$1"; n=$(basename "$f" .pdf); n="${n// /_}"
for fmt in text json; do
a=$($S/bin/lit-main2 parse "$f" --format $fmt --no-ocr -q 2>/dev/null | md5); b=$($S/bin/lit-r9 parse "$f" --format $fmt --no-ocr -q 2>/dev/null | md5)
[ "$a" != "$b" ] && echo "DIFF $fmt $n"
done
