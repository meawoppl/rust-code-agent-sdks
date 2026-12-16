# Scheduled SDK drift sweep

**Cron prompt:** From the rust-code-agent-sdks checkout, read AGENTS.md and
execute docs/scheduled-drift.md through verification and the final run report.
The existing Portal task **Update Against Schema Drift** owns this sweep.

1. Fetch current main. Run detection against that revision in an isolated
   worktree. Inspect existing provider issues and PRs, including work left by
   a previous firing. An empty issue list still requires a full scan.
2. Prepare current Claude, Muse and OpenCode binaries using
   [the CLI installation guide](installing-the-clis.md). Record their versions
   and paths. If a required binary is stale or unavailable, record that check
   as unchecked and continue with the other providers.
3. From the worktree root, run each command individually and collect **all**
   exit codes and reports. Use Python 3. Supply GEMINI_API_KEY through the
   cron host's authorized secret environment for the catalog command. Never
   include its value in output. If unavailable, run the other checks.

   | Surface | Command |
   |---|---|
   | Claude stream-json | `python3 scripts/check_claude_schema_drift.py` |
   | Codex protocol | `python3 scripts/check_codex_schema_drift.py` |
   | Muse journal | `python3 scripts/check_muse_schema_drift.py` |
   | OpenCode HTTP API | `python3 scripts/check_opencode_schema_drift.py` |
   | Antigravity harness protobuf | `python3 scripts/check_antigravity_schema_drift.py` |
   | Antigravity Gemini model IDs | `python3 scripts/check_gemini_model_catalog.py` |

   Check exit 0 means the comparison passed. Exit 1 **with a drift report**
   means investigate the diff. Exit 2, unexpected exits and tracebacks mean
   unchecked. Claude exit 3 means the shipped CLI lacks extractable source:
   follow the live and public-type checks in claude-codes/RESNAPSHOTTING.md
   and keep full extraction marked unchecked. Independently reconcile Claude
   and Codex models every sweep using [.github/model-catalog-drift.md](../.github/model-catalog-drift.md).
4. For confirmed changes, fix the affected crate directly in one PR per
   library, combining model and protocol changes where appropriate. Reuse
   an existing PR when it covers the finding. Identify the upstream revision,
   update the implementation, add a regression for the observed difference,
   then update the snapshot and rerun the same comparison. Follow AGENTS.md
   for versioning and publishing. Watch the PR checks and merge on green.
5. Use the run report for clean comparisons. For unresolved drift or a
   persistent unchecked source, keep one actionable issue per finding,
   reusing earlier issues and commenting only when evidence changes.
   Close a finding after verifying its resolution. Clean up this run's
   finished worktrees and build artifacts without disrupting concurrent work.
6. Report each surface as clean, fixed, unresolved or unchecked. Include
   versions, relevant PR/issue links and the reason for incomplete coverage.
   Use the scheduled run's failure receipt if any required check remains
   unchecked or unresolved. If time runs short, record the pending PR and CI
   state so the next firing can resume.
