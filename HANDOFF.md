# bitman HANDOFF (current state only)

main 0699c37 (6.0.0 Breaking merged 2026-12-21, #21). pm-assist allocates numbers, publishes, tags. No publish by this lane. No open PRs.
Branch bitman/field-perf (worktree C:\Projects\bitman-wt-field): next row, Field direct shift/mask and O(1) array lookup; benchmark first (12-19 numbers: u64/bit 3.3ns, array/bit_last/4096 5.1us, field/read_u32 275ns, field/write_u32 876ns). One grouped PR per PR window; keep working on the branch.
WAIT: crates.io publish of bitman 6.0.0 | check: curl -s https://crates.io/api/v1/crates/bitman -A bitman-lane-check | python -c "import sys,json;print(json.load(sys.stdin)['crate']['max_version'])" | wake: 2026-12-21T12:00:00Z
When 6.0.0 is on crates.io: read tag v6.0.0 and docs.rs doc_status, run docs/README-TRIAL.md with a fresh agent (README from the .crate), STATUS to pm-ants; also check that the test-os job passed on main (pm adds it to required checks).
Wording: public text states new behaviour only; public text carries no pointers to private records and no IP status.
Reporting: [STATUS]/[FINDING]/[ASK] to pm-ants, [READY] to pm-assist cc pm-ants. Sign "- lane: bitman". Every STATUS says "no reply wait".
Notes: src/bits.rs, tests, ROADMAP.md, CHANGELOG.md, README.md, verify.yml are CRLF; re-check after cargo fmt; `git add` explicit paths. CARGO_BUILD_JOBS=2, build-slot.py (slot wait up to 2 h; run in background). Never force-push (new branch name).
