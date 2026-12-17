# Contributing to AURES-FAMILY

## Project Status

**Phase 0 Gate Active** — Research & documentation only. No product code before Phase 0.5 research package approval.

## CI Pipeline (Source of Truth)

The only authoritative build step is defined in `.github/workflows/ci.yml`:

```yaml
jobs:
  docs:
    name: Docs Gate
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@11d5960a326750d5838078e36cf38b85af677262 # v4.4.0 (pinned SHA)
      - name: Secret scan
        # Scans for secrets in all tracked files (excludes workflow files)
      - name: Validate product docs and backlog counts
        run: python3 tools/check_docs.py
```

**Forgejo is a mirror only** — not the source of truth for CI.

## How to Contribute (Within Gates)

### 1. Documentation Changes
- Edit files in `docs/`
- Run local docs gate: `python3 tools/check_docs.py` (must exit 0)
- Commit with descriptive message
- Push freeze active — maintainers handle atomic push after billing confirmation

### 2. Research Deliveries
- Research session delivers to `research/inbox/NEW_FEATURE_*.md`
- Improvement session adopts to `improvements/log/IMPROVEMENT_*.md`
- Lead integrates to `docs/STRUCTURE.md` / `docs/ARCHITECTURE.md`
- All changes tracked via Compact notifications

### 3. CI Workflow Changes
- Modify `.github/workflows/ci.yml` only
- Must preserve: step error output to `$GITHUB_STEP_SUMMARY`, real exit codes
- Test via GitHub Actions only (no local builds)

## Branch & Commit Rules

- Main branch protected
- Conventional commits: `docs:`, `ci:`, `research:`, `improvement:`
- No product code commits before Phase 0.5 approval
- WIP=1 project-wide

## Security

- Secret scan runs on every CI
- No secrets in repo — use GitHub Environments/Secrets
- Signing keys: multi-party, never in repo

## Contact

- Lead execution: this session
- Research: session `ses_d8792b129ffewoiTaQ5QGfomcB`
- Monitor: external oversight