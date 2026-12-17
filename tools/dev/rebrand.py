#!/usr/bin/env python3
"""Rebrand an upstream CDO tree as Chief Download Officer (CDO).

The 0.5.2 import was rebranded by hand, and the 0.9.0 line left "CDO" in doc
comments and catalogs. This script is the one definition of that transform, so
every upstream import (this one is 0.6.0) runs the same rules, in the same
order, and a reviewer can see exactly what was renamed.

    python tools/dev/rebrand.py            # apply
    python tools/dev/rebrand.py --check    # report leftovers, change nothing

Rules, in order (each is a plain string replace, so later rules see earlier
results; long names come before their abbreviations):

  files   cdo.iss -> cdo.iss, cdo-release.asc -> cdo-release.asc,
          cdo-*.png/.svg/.ico -> cdo-*, ChiefDownloadOfficer fixtures -> CDO,
          com/chiefdownloadofficer -> com/chiefdownloadofficer,
          guide-mdm-*.md -> guide-cdo-*.md, cdo_tokens.xml -> cdo_tokens.xml,
          cc.cd.chiefdownloadofficer.pointers-box.* -> cc.cd....desktop

  text    "Chief Download Officer" -> "Chief Download Officer"
          "ChiefDownloadOfficer"    -> "ChiefDownloadOfficer"
          "chiefdownloadofficer"    -> "chiefdownloadofficer"
          "chiefdownloadofficer.com" -> "chiefdownloadofficer.com"
          cc.cd.chiefdownloadofficer.pointers-box -> cc.cd.chiefdownloadofficer.pointers-box
          PointersMZX/chiefdownloadofficer -> PointersMZX/chiefdownloadofficer
          github.com/anefzaoui -> github.com/PointersMZX
          "Pointers" -> "Pointers"
          package names: "cdo-<x>" -> "cdo-<x>", "cdo" -> "cdo", cdo_<x> -> cdo_<x>
          the acronym: CDO -> CDO, CDO's -> CDO's, CDOs -> CDOs
          file names: cdo.<ext> -> cdo.<ext>, cdo/ -> cdo/

What it never touches:
  - magic bytes that identify on-disk formats (MDMGEO, MDMCRSH, MDMP, MDMH,
    MDMOpenEvents, MDMDragOut): the acronym rule only matches a whole word.
  - CHANGELOG.md, ROADMAP.md and the upstream sections of ATTRIBUTION.md:
    upstream's history stays upstream's.
  - .git, target, release, _tmp, node_modules.
"""

import argparse
import os
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]

SKIP_DIRS = {".git", "target", "release", "_tmp", "node_modules", ".venv"}
# Upstream's own history and credits: their words stay.
SKIP_FILES = {"CHANGELOG.md", "ROADMAP.md"}

# Whole-word acronym: MDMGEO, MDMCRSH, MDMP, MDMH, MDMOpenEvents, MDMDragOut
# are on-disk formats or IPC names and must not change.
ACRONYM = re.compile(r"(?<![A-Za-z0-9])MDM(?![A-Za-z0-9])")
ACRONYM_POSSESSIVE = re.compile(r"(?<![A-Za-z0-9])MDM's(?![A-Za-z0-9])")
ACRONYM_PLURAL = re.compile(r"(?<![A-Za-z0-9])MDMs(?![A-Za-z0-9])")
# Package references: "cdo-app", cdo_engine, [dependencies.cdo-ipc], "cdo".
PACKAGE = re.compile(r'(?<![A-Za-z0-9_-])mdm(?=[-"\]\s/,])')
LIB = re.compile(r'(?<![A-Za-z0-9_])mdm_')
# Type names: Cdo, PeerMdm, but not CDO and not "Mdms".
TYPE = re.compile(r"(?<![A-Za-z0-9_])Mdm(?![a-z])")
# File names: cdo.json, cdo.part, cdo.iss, cdo/pieces.
FILENAME = re.compile(r'(?<![A-Za-z0-9_./-])mdm(?=[./\\])')

TEXT_RULES = [
    # Full names first, so the shorter rules never see them. The spaced lower
    # and upper case forms are here too: upstream's own docs and tests name the
    # install dir as "mister download manager" and a firewall rule's path as
    # "MISTER DOWNLOAD MANAGER", and the rebrand must reach them (the first
    # import missed them, and its tests still said MDM).
    ("Mister Download Manager", "Chief Download Officer"),
    ("MISTER DOWNLOAD MANAGER", "CHIEF DOWNLOAD OFFICER"),
    ("mister download manager", "chief download officer"),
    ("MisterDownloadManager", "ChiefDownloadOfficer"),
    ("misterdownloadmanager.com", "chiefdownloadofficer.com"),
    ("misterdownloadmanager", "chiefdownloadofficer"),
    # Identity: the bundle id, the GitHub owner and the author. Only the app's
    # own repo moves: the upstream owner also hosts dependency forks
    # (anefzaoui/egui, anefzaoui/windows-link) that the build still fetches,
    # and CDO kept the sponsor page as it was.
    ("com.misterdownloadmanager", "com.chiefdownloadofficer"),
    ("anefzaoui/chiefdownloadofficer", "PointersMZX/chiefdownloadofficer"),
    ("Ahmed Nefzaoui", "Pointers"),
]

# Files renamed by content-independent rules (path suffix match).
RENAME_SUFFIX = [
    ("cdo.iss", "cdo.iss"),
    ("cdo-release.asc", "cdo-release.asc"),
    ("ChiefDownloadOfficer-", "ChiefDownloadOfficer-"),
    ("cdo-SHA256SUMS.txt", "cdo-SHA256SUMS.txt"),
    ("cdo_tokens.xml", "cdo_tokens.xml"),
    ("cdo-symbolicate.rs", "cdo-symbolicate.rs"),
    ("cc.cd.chiefdownloadofficer.pointers-box.desktop",
     "cc.cd.chiefdownloadofficer.pointers-box.desktop"),
    ("cc.cd.chiefdownloadofficer.pointers-box.metainfo.xml",
     "cc.cd.chiefdownloadofficer.pointers-box.metainfo.xml"),
    ("guide-mdm-", "guide-cdo-"),
    ("/mdm.md", "/cdo.md"),
    ("/mdm.mdc", "/cdo.mdc"),
    ("/cdo/", "/cdo/"),
]

BINARY_SUFFIXES = {".png", ".ico", ".svg", ".webp", ".jpg", ".zip", ".gz", ".xz",
                   ".bin", ".ttf", ".otf", ".woff", ".woff2", ".pdf", ".jar"}


def wanted(path: Path) -> bool:
    parts = set(path.relative_to(ROOT).parts)
    if parts & SKIP_DIRS:
        return False
    return not (path.name in SKIP_FILES)


def rewrite_text(text: str) -> str:
    for old, new in TEXT_RULES:
        text = text.replace(old, new)
    text = PACKAGE.sub("cdo", text)
    text = LIB.sub("cdo_", text)
    text = TYPE.sub("Cdo", text)
    text = FILENAME.sub("cdo", text)
    text = ACRONYM_POSSESSIVE.sub("CDO's", text)
    text = ACRONYM_PLURAL.sub("CDOs", text)
    text = ACRONYM.sub("CDO", text)
    return text


def rebranded_name(path: Path) -> Path:
    name = path.name
    for old, new in RENAME_SUFFIX:
        if old in name or name.startswith(old.lstrip("/")):
            name = name.replace(old.lstrip("/"), new.lstrip("/"))
    name = name.replace("cdo-", "cdo-")
    if name == path.name:
        return path
    return path.with_name(name)


def run(apply: bool) -> int:
    changed = 0
    renames = []
    # What the rules above cannot express, reported from the text they leave.
    leftovers = []
    for path in sorted(ROOT.rglob("*")):
        if not path.is_file() or not wanted(path):
            continue
        if path.suffix.lower() in BINARY_SUFFIXES:
            new = rebranded_name(path)
            if new != path:
                renames.append((path, new))
            continue
        try:
            raw = path.read_text(encoding="utf-8")
        except (UnicodeDecodeError, OSError):
            new = rebranded_name(path)
            if new != path:
                renames.append((path, new))
            continue
        new_text = rewrite_text(raw)
        if new_text != raw:
            changed += 1
            if apply:
                path.write_text(new_text, encoding="utf-8", newline="")
        for m in re.finditer(r"(?<![A-Za-z0-9])CDO(?![A-Za-z0-9])|chiefdownloadofficer|"
                             r"Chief Download Officer|anefzaoui", new_text):
            leftovers.append((path.relative_to(ROOT), m.group(0)))
        new = rebranded_name(path)
        if new != path:
            renames.append((path, new))

    print(f"files rewritten: {changed}; files renamed: {len(renames)}")
    if apply:
        for old, new in renames:
            new.parent.mkdir(parents=True, exist_ok=True)
            os.replace(old, new)
        for old, new in renames:
            print(f"  {old.relative_to(ROOT)} -> {new.relative_to(ROOT)}")
    else:
        for old, new in renames:
            print(f"  would rename {old.relative_to(ROOT)} -> {new.relative_to(ROOT)}")

    if leftovers:
        print(f"leftovers to check by hand: {len(leftovers)}")
        seen = set()
        for path, token in leftovers:
            if path in seen:
                continue
            seen.add(path)
            print(f"  {path}: {token}")
    return 0


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--check", action="store_true",
                    help="report what would change; write nothing")
    args = ap.parse_args()
    return run(apply=not args.check)


if __name__ == "__main__":
    sys.exit(main())
