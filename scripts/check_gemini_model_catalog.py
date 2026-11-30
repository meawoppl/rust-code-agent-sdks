#!/usr/bin/env python3
"""Detect drift between the Gemini API model list and `AntigravityModel`.

Fetches `models.list` with `GEMINI_API_KEY`, keeps `generateContent` text
models named `gemini-*` (dropping image, audio, robotics and other non-chat
variants by name), removes the ids listed in
`antigravity-codes/tests/schemas/gemini_model_exclusions.txt`, and compares the
result with the ids in `AntigravityModel::cli_arg`
(`antigravity-codes/src/models.rs`).

Prints a Markdown report. Exit 0 = no drift, 1 = drift, 2 = could not check
(no key, network or API error) — the same contract as the schema-drift checks.
"""

import json
import os
import re
import sys
import urllib.error
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MODELS_RS = ROOT / "antigravity-codes/src/models.rs"
EXCLUSIONS = ROOT / "antigravity-codes/tests/schemas/gemini_model_exclusions.txt"
LIST_URL = "https://generativelanguage.googleapis.com/v1beta/models?pageSize=1000"

# Name fragments of `generateContent` models that are not chat/agent models.
NON_TEXT = (
    "tts", "image", "banana", "transcribe", "robotics", "computer-use",
    "omni", "customtools", "lyria", "deep-research", "antigravity-preview",
)


def fetch_models(key):
    """All models from `models.list`, following pagination."""
    models, token = [], None
    while True:
        url = LIST_URL + (f"&pageToken={token}" if token else "")
        # Key in a header, not the URL, so it never lands in logs.
        req = urllib.request.Request(url, headers={"x-goog-api-key": key})
        with urllib.request.urlopen(req, timeout=30) as resp:
            page = json.load(resp)
        models += page.get("models", [])
        token = page.get("nextPageToken")
        if not token:
            return models


def live_text_models(models):
    out = {}
    for m in models:
        mid = m.get("name", "").removeprefix("models/")
        if not mid.startswith("gemini-"):
            continue
        if "generateContent" not in m.get("supportedGenerationMethods", []):
            continue
        if any(frag in mid for frag in NON_TEXT):
            continue
        out[mid] = m.get("displayName", "")
    return out


def exclusions():
    out = {}
    for line in EXCLUSIONS.read_text().splitlines():
        line = line.strip()
        if line and not line.startswith("#"):
            mid, _, reason = line.partition(" ")
            out[mid] = reason.strip()
    return out


def crate_models():
    """Model ids in `AntigravityModel::cli_arg`, with their display names."""
    src = MODELS_RS.read_text()
    ids = dict(re.findall(r'Self::(\w+) => "(gemini-[^"]+)"', src))
    names = dict(re.findall(r'Self::(\w+) => "(Gemini [^"]+)"', src))
    return {mid: names.get(variant, "") for variant, mid in ids.items()}


def main():
    key = os.environ.get("GEMINI_API_KEY", "").strip()
    if not key:
        print("GEMINI_API_KEY is not set; model catalog not checked.")
        return 2
    try:
        live = live_text_models(fetch_models(key))
    except (urllib.error.URLError, TimeoutError, ValueError) as e:
        # Never echo the request (it carries the key); the error text doesn't.
        print(f"Could not fetch the Gemini model list: {type(e).__name__}: {e}")
        return 2

    excluded = exclusions()
    crate = crate_models()
    wanted = {mid: name for mid, name in live.items() if mid not in excluded}

    added = sorted(set(wanted) - set(crate))
    gone = sorted(set(crate) - set(live))
    stale_exclusions = sorted(set(excluded) - set(live))
    renamed = sorted(
        mid for mid in set(wanted) & set(crate)
        if crate[mid] and wanted[mid] and crate[mid] != wanted[mid]
    )

    if not (added or gone or renamed):
        print(f"No model catalog drift: {len(crate)} models match the Gemini API list.")
        if stale_exclusions:
            print("\nExclusions no longer listed by the API (safe to drop):")
            for mid in stale_exclusions:
                print(f"- `{mid}`")
        return 0

    print("# Gemini model catalog drift\n")
    print("Comparing the Gemini API `models.list` (generateContent text models)")
    print("against `AntigravityModel` in `antigravity-codes/src/models.rs`.\n")
    if added:
        print("### New in the API (add a variant, or list in the exclusions file)\n")
        for mid in added:
            print(f"- `{mid}` — {wanted[mid]}")
        print()
    if gone:
        print("### In the crate but no longer listed by the API (review before removing)\n")
        for mid in gone:
            print(f"- `{mid}`")
        print()
    if renamed:
        print("### Display name changed\n")
        for mid in renamed:
            print(f"- `{mid}`: crate `{crate[mid]}` → API `{wanted[mid]}`")
        print()
    print("Also check https://aistudio.google.com/docs/deprecations: the API keeps")
    print("listing retired models for keys that used them, so retirements must be")
    print("added to `antigravity-codes/tests/schemas/gemini_model_exclusions.txt` by hand.")
    return 1


if __name__ == "__main__":
    sys.exit(main())
