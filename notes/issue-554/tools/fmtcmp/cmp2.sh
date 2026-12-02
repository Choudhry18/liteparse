#!/bin/bash
# Usage: cmp2.sh <binA> <binB> <pdf>. Prints the pdf when the markdown differs.
a=$("$1" parse "$3" --format markdown --no-ocr -q 2>/dev/null | md5); b=$("$2" parse "$3" --format markdown --no-ocr -q 2>/dev/null | md5)
[ "$a" != "$b" ] && echo "$3"; exit 0
