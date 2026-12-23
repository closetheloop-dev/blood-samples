# blood-samples

Short sample programs that explain Blood to people who know TypeScript or Rust. Each program exists three
times, in idiomatic TypeScript, idiomatic Blood, and idiomatic Rust, with the same behavior and the
same output.

- **Blood:** use the `blood` skill if you have it; it comes with Blood, in
  `~/.blood/default/share/skill`. `blood guide <topic>` describes the installed version.
- **TypeScript:** use `bun` (`bun run`, `bun test`), not node or npm. Prefer Bun's built-ins to dependencies.
  Check types with `bun run typecheck`.
- **Rust:** run `cargo` from the root; `.cargo/config.toml` keeps all build output in `target/rust/`.
- **Layout:** everything about a program is in `programs/<program>/`. Keep the three program files in the
  same order and with matching names, so that they can be read side by side.
- **Build output:** only in `.blood/` and `target/`, never beside the source. Pass `-o` to `blood build`.
- **Tests:** they run offline and give the same result every time. Write fixtures by hand from the rules,
  not by copying a program's output. Run `scripts/compare.sh` after any change.
