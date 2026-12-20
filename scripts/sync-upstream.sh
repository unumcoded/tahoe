#!/usr/bin/env bash
set -euo pipefail

if ! git diff-index --quiet HEAD --; then
  echo "ERROR: Working tree is not clean. Commit or stash changes first."
  exit 1
fi

echo "==> Fetching upstream..."
git fetch upstream

COUNT=$(git rev-list --count HEAD..upstream/main)
echo "==> New commits on upstream/main: $COUNT"

if [ "$COUNT" -eq 0 ]; then
  echo "Already up to date."
  exit 0
fi

echo ""
echo "==> Recent upstream commits:"
git log --oneline -n 20 HEAD..upstream/main

echo ""
echo "==> Checking if Tahoe UI files are affected:"
TOUCHED=$(git diff --name-only HEAD..upstream/main -- crates/client-ui/src/ui_runtime/presentation/ || true)
if [ -z "$TOUCHED" ]; then
  echo "OK: No UI presentation files touched by upstream."
else
  echo "WARNING: Upstream modifies these UI files:"
  echo "$TOUCHED"
fi

echo ""
echo "Next step: create a test branch 'git checkout -b sync/upstream-$(date +%F)' to merge and run cargo check."
