#!/usr/bin/env bash
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$root"

if [ "$#" -gt 0 ]; then
  programs=("$@")
else
  programs=()
  for dir in programs/*/; do
    [ -d "$dir" ] || continue
    programs+=("$(basename "$dir")")
  done
fi

if [ "${#programs[@]}" -eq 0 ]; then
  echo "compare: no programs/<program> directories" >&2
  exit 1
fi

bun run typecheck

mkdir -p target/blood target/ts target/compare

if [ -f Cargo.toml ]; then
  cargo build --release
fi

fail=0

for program in "${programs[@]}"; do
  fixtures="programs/$program/fixtures"
  if [ ! -d "$fixtures" ]; then
    echo "compare: missing $fixtures" >&2
    exit 1
  fi

  echo "== $program"
  available=()

  if [ -f "programs/$program/package.blood" ]; then
    blood build "$program.main" -o "target/blood/$program"
    available+=(blood)
  else
    echo "skip: $program has no blood version"
  fi

  if [ -f "programs/$program/$program.ts" ]; then
    bun build "programs/$program/$program.ts" --compile --outfile "target/ts/$program"
    available+=(ts)
  else
    echo "skip: $program has no ts version"
  fi

  if [ -f "programs/$program/$program.rs" ] && [ -f "programs/$program/Cargo.toml" ] && [ -x "target/rust/release/$program" ]; then
    available+=(rust)
  else
    echo "skip: $program has no rust version"
  fi

  work="target/compare/$program"
  rm -rf "$work"
  mkdir -p "$work"

  cases=0
  for input in "$fixtures"/*.in "$fixtures"/*.in.escaped; do
    [ -e "$input" ] || continue
    cases=$((cases + 1))
    name=$(basename "$input")
    case "$name" in
      *.in.escaped)
        name=${name%.in.escaped}
        expanded="$work/$name.input"
        printf '%b' "$(cat "$input")" > "$expanded"
        input=$expanded
        ;;
      *.in)
        name=${name%.in}
        ;;
    esac

    for ext in stdout stderr status; do
      if [ ! -e "$fixtures/$name.$ext" ]; then
        echo "compare: missing $fixtures/$name.$ext" >&2
        exit 1
      fi
    done

    args=()
    if [ -e "$fixtures/$name.args" ]; then
      read -r -a args < "$fixtures/$name.args" || true
    fi

    for impl in "${available[@]}"; do
      case "$impl" in
        blood) bin="target/blood/$program" ;;
        ts) bin="target/ts/$program" ;;
        rust) bin="target/rust/release/$program" ;;
      esac
      out="$work/$name.$impl.stdout"
      err="$work/$name.$impl.stderr"
      stat="$work/$name.$impl.status"
      status=0
      "$bin" "${args[@]}" < "$input" > "$out" 2> "$err" || status=$?
      printf '%s\n' "$status" > "$stat"

      for ext in stdout stderr status; do
        actual="$work/$name.$impl.$ext"
        expected="$fixtures/$name.$ext"
        if ! cmp -s "$actual" "$expected"; then
          echo "FAIL: $program/$name $impl $ext differs from expected" >&2
          diff -u "$expected" "$actual" >&2 || true
          fail=1
        fi
      done
    done

    if [ "${#available[@]}" -gt 1 ]; then
      baseline="${available[0]}"
      for impl in "${available[@]:1}"; do
        for ext in stdout stderr status; do
          if ! cmp -s "$work/$name.$baseline.$ext" "$work/$name.$impl.$ext"; then
            echo "FAIL: $program/$name $baseline and $impl $ext differ" >&2
            diff -u "$work/$name.$baseline.$ext" "$work/$name.$impl.$ext" >&2 || true
            fail=1
          fi
        done
      done
    fi
  done

  if [ "$cases" -eq 0 ]; then
    echo "compare: no .in fixtures in $fixtures" >&2
    exit 1
  fi

  echo "ok: $program ($cases cases)"
done

exit "$fail"
