# bitman HANDOFF (current state only)

main 4c373ee (5.0.0 allocated, #20 merged 2026-12-20). pm-assist allocates numbers, publishes, tags. No publish by this lane.
Branch bitman/deps-ci-width-r2 (worktree C:\Projects\bitman-wt-next, rebased onto main, one grouped PR, Breaking): Bits::zero()/one() 1 bit wide, criterion 0.8.2, test-os job (windows, macos), README gaps, tests/bits_misc.rs, docs/MUTATION.md (run 1 + rerun), docs/README-TRIAL.md. PR opens at 2026-12-21T00:05Z (pm-assist ruling): then [READY] to pm-assist cc pm-ants, keep the Breaking class in the PR text, wait for merge, delete branch + worktree.
WAIT: PR window for bitman/deps-ci-width-r2 | check: gh pr list --repo ciresnave/bitman --head bitman/deps-ci-width-r2 --state all | wake: 2026-12-21T00:05:00Z
Later rows: Field direct shift/mask and O(1) array lookup (benchmark first; 12-19 bench numbers in the STATUS), deps check at each task, README trial on the next published version (docs/README-TRIAL.md).
Wording: plain behaviour changes only, no statement of earlier behaviour (pm ruling 2026-12-17). No patent text, paths or sweep status in any public file, commit or PR (pm-assist hold 2026-12-20).
Reporting: [STATUS]/[FINDING]/[ASK] to pm-ants, [READY] to pm-assist cc pm-ants. Sign "- lane: bitman". Every STATUS says "no reply wait".
Notes: src/bits.rs, tests, ROADMAP.md, CHANGELOG.md, README.md, verify.yml are CRLF; re-check after cargo fmt; `git add` explicit paths. CARGO_BUILD_JOBS=2, build-slot.py (slot wait up to 2 h; run in background). Never force-push (new branch name).
