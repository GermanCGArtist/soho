#!/bin/sh
# Verify a Soho repository, back up a stopped world into it, then verify again.
# Usage: ./backup.sh <world folder or zip> <repository folder> [new folder for a test restore]
# Use the third argument regularly: only a restore proves that the snapshot can be restored.
# Put soho on your PATH, or set SOHO to the executable.
set -eu

if [ $# -lt 2 ]; then
    echo "usage: $0 WORLD REPO [TEST_RESTORE_FOLDER]" >&2
    exit 2
fi
world=$1
repo=$2
soho=${SOHO:-soho}

[ -e "$world" ] || { echo "World not found: $world" >&2; exit 1; }
[ -f "$repo/SOHO" ] || "$soho" init "$repo"
if [ -e "$repo/pending" ]; then
    echo "An earlier backup did not finish. See docs/troubleshooting.md before moving $repo/pending." >&2
    exit 1
fi

# Stops on damage that verify can see. It cannot see a lost or deleted snapshot folder: if one is gone, or repair
# cannot fix a damaged one, start a new repository. Backups there can succeed and still be impossible to restore.
"$soho" verify "$repo"

# Sortable and free of characters that Soho rejects in an ID.
id=$(date -u +%Y-%m-%d_%H-%M-%SZ)
"$soho" backup "$repo" "$world" "$id"
"$soho" verify "$repo"
echo "Backup $id written and the repository files passed verify."

if [ $# -ge 3 ]; then
    "$soho" restore "$repo" "$id" "$3"
    echo "Restored $id to $3. Check it, then delete it yourself."
else
    echo "Restore not tested. Give a new folder as third argument to test it."
fi
