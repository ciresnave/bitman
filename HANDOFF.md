# bitman HANDOFF (current state only)

main 386eb17 (#22 field-perf merged 2026-12-23, stamped 6.1.0 by pm-assist; #21 = 6.0.0). pm-assist allocates numbers, publishes, tags. No publish by this lane. No open PRs; no open branches except bitman/handoff-r3 (this file; batch it into the next PR, one PR per day).
WAIT: crates.io publish of bitman 6.0.0 or 6.1.0 (crates.io showed 5.0.0 on 2026-12-23) | check: curl -s https://crates.io/api/v1/crates/bitman -A bitman-lane-check | wake: 2026-12-24T08:00:00Z
When a new version is on crates.io: read its tag v<version>, docs.rs status.json, run docs/README-TRIAL.md with a fresh sonnet agent (README from the .crate), STATUS to pm-ants.
Next rows: weekly deps check; README/doc follow-ups; cargo-mutants on any new code (-j1, own target and output dir, record in docs/MUTATION.md).
Wording: public text states new behaviour only; public text carries no pointers to private records and no IP status.
Reporting: [STATUS]/[FINDING]/[ASK] to pm-ants, [READY] to pm-assist cc pm-ants. Sign "- lane: bitman". Every STATUS says "no reply wait".
Notes: src/*.rs, tests, ROADMAP.md, CHANGELOG.md, README.md, verify.yml, HANDOFF.md are CRLF; re-check after cargo fmt; `git add` explicit paths. CARGO_BUILD_JOBS=2, build-slot.py for every cargo build (slot wait 1-2 h; run in background). Never force-push (new branch name). A cancelled macOS test-os with zero steps is runner capacity: tell pm-assist, do not loop reruns.
