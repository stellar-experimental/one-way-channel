#!/usr/bin/env sh
# Run channel rule modules on the local Certora Soroban Prover, in Docker.
# usage: certora/local/prove.sh [module ...]   (default: every module)
# Results go to certora_out/<module>. Set LOOP_ITER to override the loop bound (default 3).
set -eu

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
image=one-way-channel-certora:local

docker image inspect "$image" >/dev/null 2>&1 || docker build -t "$image" "$here"
[ $# -gt 0 ] || set -- invariant_rules funding withdrawal closing

status=0
for module in "$@"; do
  echo "== $module"
  docker run --rm \
    -v "$root:/work" \
    -v one-way-channel-certora-target:/work/target \
    -v one-way-channel-certora-registry:/opt/cargo/registry \
    -v one-way-channel-certora-git:/opt/cargo/git \
    -e LOOP_ITER \
    "$image" python /work/certora/local/run_local.py /work "$module" || status=1
done
exit "$status"
