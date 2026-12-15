#!/usr/bin/env python3
"""بوابة وثائق أولية: ملفات مطلوبة + مراحل 0..7 + مجموع بنود BACKLOG = 108."""
import re
import sys
from pathlib import Path

root = Path(__file__).resolve().parent.parent
required = [
    "README.md", "AGENTS.md", "docs/ARCHITECTURE.md", "docs/ROADMAP.md",
    "docs/BACKLOG.md", "docs/REVIEW_GAPS.md",
]
errors = []
for rel in required:
    if not (root / rel).is_file():
        errors.append(f"missing: {rel}")

roadmap = (root / "docs/ROADMAP.md").read_text(encoding="utf-8") if (root / "docs/ROADMAP.md").exists() else ""
for phase in range(8):
    if f"Phase {phase}" not in roadmap and f"المرحلة {phase}" not in roadmap and not re.search(rf"Phase {phase} ", roadmap):
        errors.append(f"roadmap missing Phase {phase}")

backlog = (root / "docs/BACKLOG.md").read_text(encoding="utf-8") if (root / "docs/BACKLOG.md").exists() else ""
sections = re.split(r"^## ", backlog, flags=re.M)[1:]
total = 0
for sec in sections:
    m = re.search(r"\((\d+)\)", sec.splitlines()[0])
    declared = int(m.group(1)) if m else -1
    items = len(re.findall(r"^- \[.\]", sec, flags=re.M))
    total += items
    if declared != items:
        errors.append(f"backlog count mismatch in '{sec.splitlines()[0]}': declared {declared} != items {items}")
if total != 108:
    errors.append(f"backlog total {total} != 108")

summary = ["# AURES-FAMILY docs gate", f"- required files: {len(required)}", f"- backlog items: {total}"]
if errors:
    summary.append("- result: FAILED")
    summary += [f"- ERROR: {e}" for e in errors]
    Path("/tmp/step_summary.md").write_text("\n".join(summary), encoding="utf-8")
    print("\n".join(summary))
    sys.exit(1)
summary.append("- result: PASSED")
print("\n".join(summary))
