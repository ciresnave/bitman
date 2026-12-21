# bitman HANDOFF (current state only)

main 0699c37 (6.0.0 Breaking merged 2026-12-21, #21). pm-assist allocates numbers, publishes, tags. No publish by this lane. No open PRs.
Branch bitman/field-perf (worktree C:\Projects\bitman-wt-field, head pushed, complete, no PR): Field read/write without copies, BitMan::fixed_bit_width + arithmetic lookup, From<Vec<Bit>>; measured (slot run 2026-12-21, main 0699c37 vs branch, 2 rounds, STATUS sent): array bit_last/4096 3.9us to 2.0ns, field read 245-283ns to 140-152ns; write_u32 ranges overlap (main 0.78-2.97us, branch 0.50-0.55us): claim nothing for write; state box load in the PR (31+ rust procs, then 11); clippy clean, tests pass. Worktree C:\Projects\bitman-wt-base is a detached baseline at 0699c37: remove it after the PR (git worktree remove).
WAIT: PR window for bitman/field-perf (one PR per day; 12-21 used by #21) | check: gh pr list --repo ciresnave/bitman --head bitman/field-perf --state all | wake: 2026-12-22T00:05:00Z
At the window: rebase on main if it moved (new branch name, no force-push), ONE PR (class for pm-assist; additive API), plain text stating new behaviour and only the measured numbers, [READY] to pm-assist cc pm-ants; test-os and the other required checks must show green.
WAIT: crates.io publish of bitman 6.0.0 | check: cargo search bitman --limit 1 | wake: 2026-12-21T20:00:00Z
When 6.0.0 is on crates.io: read tag v6.0.0 and docs.rs doc_status, run docs/README-TRIAL.md with a fresh agent (README from the .crate), STATUS to pm-ants.
Wording: public text states new behaviour only; public text carries no pointers to private records and no IP status.
Reporting: [STATUS]/[FINDING]/[ASK] to pm-ants, [READY] to pm-assist cc pm-ants. Sign "- lane: bitman". Every STATUS says "no reply wait".
Notes: src/bits.rs, src/lib.rs, tests, ROADMAP.md, CHANGELOG.md, README.md, verify.yml are CRLF; re-check after cargo fmt; `git add` explicit paths. CARGO_BUILD_JOBS=2, build-slot.py for every cargo build (slot wait 1-2 h; run in background). Never force-push (new branch name).
