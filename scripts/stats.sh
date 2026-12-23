#!/usr/bin/env bash
# Build every program from nothing in each language, and print Markdown tables with the size of the
# source, the binary, and everything the build leaves on disk, and the time it took. Then change one line
# and build again, to time that too.
#
#   scripts/stats.sh [program...]      default: all programs
#
# Works in target/stats/, which it empties first. Needs blood, bun, cargo, strip, and the network the
# first time. Installed toolchains and downloaded packages are not counted.
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$root"
work=$root/target/stats
rm -rf "$work"
mkdir -p "$work"

if [ "$#" -gt 0 ]; then
  programs=("$@")
else
  programs=()
  for dir in programs/*/; do programs+=("$(basename "$dir")"); done
fi

blood=$(command -v blood)
declare -A lines binary disk seconds again

bytes_on_disk() { du -s --block-size=1 --total "$@" | tail -1 | cut -f1; }
now() { date +%s%N; }

# Size of a program without debugging symbols: Blood leaves them out by default, and Rust does not.
stripped_size() {
  strip -o "$work/stripped" "$1"
  stat -c %s "$work/stripped"
}

# Lines of code in a source file: not blank lines, comments, or tests. The samples only use // comments.
# tour.blood has its tests in the same file, and the Rust files have a line or two that include theirs.
code_lines() {
  awk '
    /^test "/ { in_test = 1 }
    in_test { if ($0 == "}") in_test = 0; next }
    /^[[:space:]]*(\/\/|$)/ { next }
    /^[[:space:]]*(#\[cfg\(test\)\]|#\[path = |mod tests;)/ { next }
    { n++ }
    END { print n + 0 }' "$1"
}

# Change the first error message in a source file. All programs have one in all three languages.
change_line() { sed -i -E '0,/["`](error|usage): /s/(["`])(error|usage): /\1changed: /' "$1"; }
# Usage: must_differ BINARY OLD_CHECKSUM. Without this, a build that did nothing would look fast.
must_differ() { [ "$(cksum <"$1")" != "$2" ] || { echo "stats: the change had no effect on $1" >&2; exit 1; }; }

# Blood keeps a store beside the workspace and caches in $HOME, so each build gets its own copy of
# both. Usage: blood_in DIR ARG...
blood_in() {
  local dir=$1
  shift
  (cd "$dir/src" && HOME="$dir/home" XDG_CACHE_HOME="$dir/home/.cache" TMPDIR="$dir/tmp" "$blood" "$@") \
    >>"$work/log" 2>&1
}
blood_workspace() { # DIR PROGRAM...
  local dir=$1 program
  shift
  mkdir -p "$dir/src/programs" "$dir/home" "$dir/tmp" "$dir/out"
  cp workspace.blood "$dir/src/"
  for program in "$@"; do
    cp -r "programs/$program" "$dir/src/programs/"
    rm -f "$dir/src/programs/$program"/*.test.ts   # or `bun test` in this repo would run them, too
    if grep -q "source: .Blood" "programs/$program/package.blood"; then cp package.lock "$dir/src/"; fi
  done
  if [ -e "$dir/src/package.lock" ]; then blood_in "$dir" pkg fetch; fi
}
blood_disk() { bytes_on_disk --exclude=pkgs "$1/src/.blood" "$1/home" "$1/tmp" "$1/out"; }

cargo fetch --locked >>"$work/log" 2>&1

# TypeScript and Rust are built from this copy, because the measurement changes the source.
copy=$work/copy
mkdir -p "$copy"
cp -r Cargo.toml Cargo.lock package.json tsconfig.json programs "$copy/"
rm -f "$copy"/programs/*/*.test.ts
# Type-check one program without its tests, using the settings in tsconfig.json.
typecheck_ts() {
  printf '{"extends":"./copy/tsconfig.json","include":["./copy/programs/%s/%s.ts"]}\n' "$1" "$1" > "$work/tsconfig.json"
  (cd "$work" && bun --bun tsc --noEmit --incremental false -p tsconfig.json) >>"$work/log" 2>&1
}
build_ts() {
  typecheck_ts "$1"
  (cd "$copy" && bun build "programs/$1/$1.ts" --compile --outfile "$2") >>"$work/log" 2>&1
}
build_rust() { (cd "$copy" && CARGO_TARGET_DIR=$2 cargo build --release --locked -p "$1") >>"$work/log" 2>&1; }

for program in "${programs[@]}"; do
  echo "building $program" >&2

  dir=$work/ts/$program
  mkdir -p "$dir"
  start=$(now)
  build_ts "$program" "$dir/$program"
  seconds[ts,$program]=$(($(now) - start))
  binary[ts,$program]=$(stat -c %s "$dir/$program")
  disk[ts,$program]=$(bytes_on_disk "$dir")
  lines[ts,$program]=$(code_lines "programs/$program/$program.ts")
  old=$(cksum <"$dir/$program")
  change_line "$copy/programs/$program/$program.ts"
  start=$(now)
  build_ts "$program" "$dir/$program"
  again[ts,$program]=$(($(now) - start))
  must_differ "$dir/$program" "$old"

  dir=$work/blood/$program
  blood_workspace "$dir" "$program"
  start=$(now)
  blood_in "$dir" build "$program.main" -o "$dir/out/$program"
  seconds[blood,$program]=$(($(now) - start))
  binary[blood,$program]=$(stripped_size "$dir/out/$program")
  disk[blood,$program]=$(blood_disk "$dir")
  lines[blood,$program]=$(code_lines "programs/$program/$program.blood")
  old=$(cksum <"$dir/out/$program")
  change_line "$dir/src/programs/$program/$program.blood"
  start=$(now)
  blood_in "$dir" build "$program.main" -o "$dir/out/$program"
  again[blood,$program]=$(($(now) - start))
  must_differ "$dir/out/$program" "$old"

  dir=$work/rust/$program
  start=$(now)
  build_rust "$program" "$dir"
  seconds[rust,$program]=$(($(now) - start))
  binary[rust,$program]=$(stripped_size "$dir/release/$program")
  disk[rust,$program]=$(bytes_on_disk "$dir")
  lines[rust,$program]=$(code_lines "programs/$program/$program.rs")
  old=$(cksum <"$dir/release/$program")
  change_line "$copy/programs/$program/$program.rs"
  start=$(now)
  build_rust "$program" "$dir"
  again[rust,$program]=$(($(now) - start))
  must_differ "$dir/release/$program" "$old"
done

size() { awk -v b="$1" 'BEGIN { if (b < 1e6) printf "%.0f KB", b / 1e3; else if (b < 1e8) printf "%.1f MB", b / 1e6; else printf "%.0f MB", b / 1e6 }'; }
plain() { echo "$1"; }
duration() { awk -v n="$1" 'BEGIN { printf "%.1f s", n / 1e9 }'; }

table() { # TITLE ARRAY FORMAT
  local -n values=$2
  local program
  printf '\n**%s**\n\n| Program | TypeScript | Blood | Rust |\n| --- | ---: | ---: | ---: |\n' "$1"
  for program in "${programs[@]}"; do
    printf '| `%s` | %s | %s | %s |\n' "$program" "$($3 "${values[ts,$program]}")" \
      "$($3 "${values[blood,$program]}")" "$($3 "${values[rust,$program]}")"
  done
}

table "Disk space used by one clean build" disk size
table "Size of the binary, without debugging symbols" binary size
table "Time for one clean build" seconds duration
table "Time to build again after changing one line" again duration
table "Lines of code, without blank lines, comments, and tests" lines plain

if [ "$#" -eq 0 ]; then
  echo "building everything together" >&2
  dir=$work/all
  mkdir -p "$dir/ts"
  row() { # LABEL
    printf '| %s | %s | %s | %s |\n' "$1" "$(size "$(bytes_on_disk "$dir/ts")")" \
      "$(size "$(blood_disk "$dir/blood")")" "$(size "$(bytes_on_disk "$dir/rust")")"
  }
  for program in "${programs[@]}"; do
    bun build "programs/$program/$program.ts" --compile --outfile "$dir/ts/$program" >>"$work/log" 2>&1
  done
  blood_workspace "$dir/blood" "${programs[@]}"
  for program in "${programs[@]}"; do
    blood_in "$dir/blood" build "$program.main" -o "$dir/blood/out/$program"
  done
  CARGO_TARGET_DIR=$dir/rust cargo build --release --locked >>"$work/log" 2>&1
  printf '\n**Disk space used by all %s programs together**\n\n' "${#programs[@]}"
  printf '| | TypeScript | Blood | Rust |\n| --- | ---: | ---: | ---: |\n'
  row "Built"

  echo "testing everything" >&2
  bun test >>"$work/log" 2>&1
  blood_in "$dir/blood" test
  CARGO_TARGET_DIR=$dir/rust cargo test --locked >>"$work/log" 2>&1
  row "Built and tested"
fi

printf '\nMeasured on %s with:\n\n' "$(uname -sm)"
printf -- '- %s\n' "$("$blood" --version)" "$(clang --version | head -1)" "bun $(bun --revision)" "$(rustc --version)"
printf '\nThe times depend on the machine.\n'
