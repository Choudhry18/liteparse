#!/bin/bash
# Usage: cmp13.sh <pdf>. Prints "md <pdf>" or "json <pdf>" when r11 and r13 differ.
S="${S:?set S to the work directory}"
for f in markdown json; do
  a=$("$S/bin/lit-r11" parse "$1" --format $f --no-ocr -q 2>/dev/null | md5)
  b=$("$S/bin/lit-r13" parse "$1" --format $f --no-ocr -q 2>/dev/null | md5)
  [ "$a" != "$b" ] && echo "$f $1"
done
exit 0
