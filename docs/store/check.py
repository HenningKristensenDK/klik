"""Checks the Store listing texts against Partner Center's limits.

Run from the repo root:  python docs/store/check.py
Add --fix to write the real character counts into the files.

Checks: every text block that states "this text: N" (or "denne tekst: N"),
every product feature, keyword and caption row (`text` | N), the limits
(description 10,000, short description 1,000, features 200 and at most 20,
keywords 40 each, at most 7 and 21 unique words, copyright 200,
license 10,000, developed by 255, captions 200), and no em-dashes.
Line breaks count as one character.
"""

import re
import sys
from pathlib import Path

HERE = Path(__file__).parent
FILES = ["listing-en.md", "listing-da.md", "screenshots.md"]
FIX = "--fix" in sys.argv

# Heading words -> limit, for text blocks.
BLOCK_LIMITS = [
    ("short description", 1000),
    ("description", 10000),
    ("copyright", 200),
    ("license", 10000),
    ("developed by", 255),
]

errors: list[str] = []


def num(s: str) -> int:
    return int(s.replace(",", "").replace(".", ""))


for name in FILES:
    path = HERE / name
    text = path.read_text(encoding="utf-8")
    if "—" in text:
        errors.append(f"{name}: contains an em-dash")
    lines = text.split("\n")
    out = list(lines)
    heading = ""
    section = ""
    features = keywords = 0
    words: set[str] = set()
    i = 0
    while i < len(lines):
        line = lines[i]
        if line.startswith("## "):
            section = line.lower()
        if line.startswith("### "):
            heading = line
            low = line.lower()
            features = 0 if "feature" in low else features
        # A text block under a heading.
        if line.strip() == "```text":
            j = i + 1
            while lines[j].strip() != "```":
                j += 1
            block = "\n".join(lines[i + 1 : j])
            n = len(block)
            low = heading.lower()
            limit = next((lim for key, lim in BLOCK_LIMITS if key in low), None)
            m = re.search(r"(this text|denne tekst): ([\d,]+)", heading)
            if m and num(m.group(2)) != n:
                errors.append(f"{name}: '{heading[4:40]}' says {m.group(2)}, is {n}")
                if FIX:
                    k = lines.index(heading)
                    out[k] = heading.replace(m.group(0), f"{m.group(1)}: {n:,}")
            if limit and n > limit:
                errors.append(f"{name}: '{heading[4:40]}' is {n}, over {limit}")
            print(f"{name}: {heading[4:60]:<60} {n:>6}")
            i = j
        # A row: | # | `text` | N |
        m = re.match(r"\|\s*(\d+)\s*\|\s*`([^`]+)`\s*\|\s*(\d+)\s*\|", line)
        if m:
            value, stated = m.group(2), int(m.group(3))
            n = len(value)
            low = heading.lower()
            if "keyword" in low:
                limit = 40
                keywords += 1
                words.update(value.lower().split())
            elif "feature" in low:
                limit = 200
                features += 1
            else:
                limit = 200  # captions
            if n != stated:
                errors.append(f"{name}: '{value[:40]}' says {stated}, is {n}")
                if FIX:
                    out[i] = line[: m.start(3)] + str(n) + line[m.end(3) :]
            if n > limit:
                errors.append(f"{name}: '{value[:40]}' is {n}, over {limit}")
        i += 1
    if features > 20:
        errors.append(f"{name}: {features} features, over 20")
    if keywords:
        print(f"{name}: keywords {keywords}, unique words {len(words)}")
        if keywords > 7 or len(words) > 21:
            errors.append(f"{name}: keywords {keywords} (max 7), unique words {len(words)} (max 21)")
    if FIX:
        path.write_text("\n".join(out), encoding="utf-8")

if errors:
    print("\n".join(["", "FAIL"] + errors))
    sys.exit(0 if FIX else 1)
print("\nPASS: every count matches and every field is within its limit.")
