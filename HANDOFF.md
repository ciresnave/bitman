# bitman HANDOFF (current state only)

main 445471b (4.0.0). PR #20 (branch bitman/op-assign-truncate, worktree C:\Projects\bitman-wt-opassign; Breaking assign ops, patent file removed, bits_misc tests) is green at the gate. pm-assist allocates numbers, publishes, tags. No publish by this lane.
Branch bitman/deps-ci-width (worktree C:\Projects\bitman-wt-next, stacked on #20, NO PR yet, pm-ants 2026-12-19: no second PR while #20 is at the gate): Bits::zero()/one() 1 bit (Breaking), criterion 0.8.2, test-os job (windows, macos), README gaps. When #20 merges: rebase onto main, open ONE PR in the 12-20+ window, [READY] to pm-assist cc pm-ants; keep the Breaking class in the PR text. Then delete both branches and worktrees.
cargo-mutants run started 2026-12-19 on 82e5cb7: -j1, CARGO_TARGET_DIR C:/cb/bitman-mut, out C:/cb/bitman-mut-out (log in TEMP/mut.out). Next: write docs/MUTATION.md (one file per run, jobs and target dir stated, survivors killed by tests or justified, format of PersistAnt/docs/MUTATION.md).
Later rows: Field direct shift/mask and O(1) array lookup (benchmark first; numbers in the 12-19 STATUS), deps check at each task.
Wording: plain behaviour changes only, no statement of earlier behaviour (pm ruling 2026-12-17). No patent numbers or readings in the repo (private copy C:/Projects/patent-records/bitman/).
Reporting: [STATUS]/[FINDING]/[ASK] to pm-ants, [READY] to pm-assist cc pm-ants. Sign "- lane: bitman". Every STATUS says "no reply wait".
Notes: src/bits.rs, tests, ROADMAP.md, CHANGELOG.md, README.md, verify.yml are CRLF; re-check after cargo fmt; `git add` explicit paths. CARGO_BUILD_JOBS=2, build-slot.py (slot wait up to 2 h; run in background). Never force-push.
