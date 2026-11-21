#!/bin/sh
# Run a command for the fork on RWX (Kris, 2026-11-16: builds leave moirai; shared budget).
#   tools/rwx.sh 'cargo build -p zed --keep-going'
#   tools/rwx.sh 'cargo test -p project_panel'
# Packs this working tree (tracked + untracked, minus ignored), uploads it to the private
# hetzner:sophia-rs-ci bucket (under zed/; Hetzner refused a new bucket), hands RWX a pre-signed link that expires in 1 hour, waits, prints
# the tail of the output (compiler errors in full, progress lines dropped) and downloads
# $DIST into out/rwx/dist/. A successful build leaves the binary at out/rwx/dist/zed.
# The rwx wrapper refuses to start compute once the shared budget is spent.
set -eu
top=$(cd "$(dirname "$0")/.." && pwd)
tmp=${TMPDIR:-/mnt/storage/krisyotam/tmp}
case $tmp in /tmp*) tmp=/mnt/storage/krisyotam/tmp ;; esac
stamp=$(date +%Y%m%d-%H%M%S)-$$
stage=$tmp/zed-rwx-$stamp
tarball=$tmp/zed-src-$stamp.tar.gz
object=hetzner:sophia-rs-ci/zed/src-$stamp.tar.gz
mkdir -p "$stage/zed" "$top/out/rwx"
trap 'rm -rf "$stage" "$tarball"; rclone deletefile "$object" 2>/dev/null || true' EXIT
(cd "$top" && git ls-files -co --exclude-standard -z | grep -zv '^out/' | xargs -0 cp --parents -t "$stage/zed" 2>/dev/null) || true
tar -C "$stage" -czf "$tarball" zed
rclone copyto "$tarball" "$object"
url=$(rclone link --expire 1h "$object")
# Start from outside git, or the CLI also uploads a diff of local changes.
mkdir -p "$stage/rwx/.rwx" && cp "$top/.rwx/zed.yml" "$stage/rwx/.rwx/"
cd "$stage/rwx"
json=$tmp/zed-rwx-run-$stamp.json
status=0
title=$(printf '%s' "${*:-true}" | cut -c1-80)
rwx run .rwx/zed.yml --init "source-url=$url" --init "command=${*:-true}" --title "zed: $title" --wait --json >"$json" 2>/dev/null || status=$?
run=$(python3 -I -c 'import json,sys; t=open(sys.argv[1]).read(); d=json.loads(t[t.index("{"):]); print(d["RunID"], d["ResultStatus"], d["RunURL"])' "$json") || { cat "$json" >&2; exit 1; }
set -- $run
echo "rwx run $1: $2 ($3)" >&2
logs=$tmp/zed-rwx-logs-$stamp
if rwx logs "$1" --task run --output "$logs" >/dev/null 2>&1; then
	find "$logs" -type f -exec cat {} + | cut -f3- | grep -v -E '^\s+(Compiling|Checking|Downloaded|Downloading|Fresh|Updating|Locking|Adding) ' >"$top/out/rwx/last.log"
	tail -n "${ZED_RWX_LOG_LINES:-200}" "$top/out/rwx/last.log"
fi
rm -rf "$logs" "$json"
rm -rf "$top/out/rwx/dist"
rwx artifacts download "$1" --task run dist --auto-extract --output "$top/out/rwx/dist" >/dev/null 2>&1 || true
if [ -f "$top/out/rwx/dist/zed.zst" ]; then zstd -q -d --rm "$top/out/rwx/dist/zed.zst" && chmod +x "$top/out/rwx/dist/zed"; fi
[ "$2" = succeeded ] && [ "$status" = 0 ]
