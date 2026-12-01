#!/usr/bin/env bash
set -e
day=$1
if [ -z "$day" ]; then echo "usage: ./newday.sh <day number>"; exit 1; fi
pad=$(printf "%02d" "$day")
file="src/bin/day_$pad.rs"
if [ -e "$file" ]; then echo "$file already exists"; exit 1; fi
sed "s/DAY/$day/" template.rs > "$file"
touch "inputs/day_$pad.txt"
echo "Created $file and inputs/day$pad.txt"
