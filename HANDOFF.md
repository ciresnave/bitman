# bitman HANDOFF (current state only)

main 445471b (4.0.0). PR #20 (branch bitman/op-assign-truncate, worktree C:\Projects\bitman-wt-opassign, Breaking: assign ops truncate; patent file removed; bits_misc tests; this HANDOFF) is at the gate (pm-assist). pm-assist allocates numbers, publishes, tags. No publish by this lane.
Queue (pm-ants [TASK] 2026-12-17, in order, do NOT soft-stop): 1 criterion 0.7.0 -> latest (0.8.2; read API diff, run benches once in a slot); 2 decide width of Bits::zero()/one() (192 today; options 128 or 1): STATUS to pm-ants in plain words, no code until ruled; 3 README operator semantics; 4 fresh-eyes trial of 4.0.0 (subagent started 2026-12-17, result pending) + cargo-mutants + MUTATION-RECORD; 5 docs.rs metadata; 6 benchmark-driven perf rows last; 7 deps latest + coderipper pin (main 28e8dec6 or v0.52.4 2cd65692 or newer): check both.
One grouped PR per PR window; new branch after #20 merges (delete branch + worktree then).
CHANGELOG/commit/PR wording: plain behaviour changes only, no statement of earlier behaviour (pm ruling 2026-12-17). No patent numbers or readings in the repo (private copy: C:/Projects/patent-records/bitman/).
Reporting: [STATUS]/[FINDING]/[ASK] to pm-ants, [READY] to pm-assist cc pm-ants. Sign "- lane: bitman". Every STATUS says "no reply wait".
Notes: src/bits.rs, src/lib.rs, tests, ROADMAP.md, CHANGELOG.md, verify.yml are CRLF; re-check after cargo fmt; `git add` explicit paths. CARGO_BUILD_JOBS=2, build-slot.py (slot wait can be 25 min; run in background). Primary has untracked `supertool` (not ours). Never force-push.
