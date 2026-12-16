#!/usr/bin/env python3
"""بوابة وثائق أولية: ملفات مطلوبة + مراحل 0..7 + مجموع بنود BACKLOG = 108 + روابط داخلية.

النتيجة (نجاحًا وفشلًا) تُطبع في stdout وتُكتب في $GITHUB_STEP_SUMMARY إن وُجد،
وإلا في /tmp/step_summary.md محليًا. كود الخروج الحقيقي محفوظ: 1 عند أي خطأ.
"""
import os
import re
import sys
from pathlib import Path
from urllib.parse import unquote

root = Path(__file__).resolve().parent.parent
required = [
    "README.md", "AGENTS.md", "docs/ARCHITECTURE.md", "docs/ROADMAP.md",
    "docs/BACKLOG.md", "docs/REVIEW_GAPS.md", "docs/STRUCTURE.md",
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

# روابط Markdown الداخلية: تُتجاهل الخارجية والمرساة فقط وكتل الشيفرة المسوّرة.
md_files = [root / "README.md", root / "AGENTS.md"] + sorted((root / "docs").glob("*.md"))
link_re = re.compile(r"\[[^\]]*\]\(([^)\s]+)\)")
for md in md_files:
    if not md.is_file():
        continue
    text = re.sub(r"```.*?```", "", md.read_text(encoding="utf-8"), flags=re.S)
    for target in link_re.findall(text):
        if target.startswith(("http://", "https://", "mailto:", "#")):
            continue
        path_part = unquote(target.split("#", 1)[0].split("?", 1)[0])
        if not path_part:
            continue
        resolved = (md.parent / path_part).resolve()
        if not resolved.is_relative_to(root):
            errors.append(f"link escapes repo root in {md.relative_to(root)}: {target} -> {resolved}")
            continue
        if not resolved.exists():
            errors.append(f"broken link in {md.relative_to(root)}: {target} -> {resolved}")

summary = ["# AURES-FAMILY docs gate", f"- required files: {len(required)}", f"- backlog items: {total}"]
if errors:
    summary.append("- result: FAILED")
    summary += [f"- ERROR: {e}" for e in errors]
else:
    summary.append("- result: PASSED")
text = "\n".join(summary)
print(text)
dest = os.environ.get("GITHUB_STEP_SUMMARY")
if dest:
    with open(dest, "a", encoding="utf-8") as fh:
        fh.write(text + "\n")
else:
    Path("/tmp/step_summary.md").write_text(text + "\n", encoding="utf-8")
sys.exit(1 if errors else 0)
