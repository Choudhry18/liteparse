#!/bin/bash
# Usage: cmp11.sh <pdf>. Prints the formats where main2 and r11 differ.
S="${S:?set S to the work directory}"
f="$1"
for fmt in text json; do
  a=$("$S/bin/lit-main2" parse "$f" --format $fmt --no-ocr -q 2>/dev/null | md5)
  b=$("$S/bin/lit-r11" parse "$f" --format $fmt --no-ocr -q 2>/dev/null | md5)
  [ "$a" != "$b" ] && echo "$fmt $f"
done
exit 0
