#!/usr/bin/env sh
# Run channel rule modules on the local Certora Soroban Prover, in Docker.
# usage: certora/local/prove.sh               run all modules in one container (see suite.sh)
#        certora/local/prove.sh module ...    run these modules, one after the other
# Results go to certora_out/<module>. LOOP_ITER sets the loop bound (default 3).
# MAX_RULES sets the number of rules that run at the same time in a module (default: one for each CPU).
# Without modules, MAX_RULES sets the total for suite.sh. If it is not set, suite.sh calculates it from the CPUs and the memory.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
image=one-way-channel-certora:local

docker image inspect "$image" >/dev/null 2>&1 || docker build -t "$image" "$here"

run() {
  docker run --rm \
    -v "$root:/work" \
    -v one-way-channel-certora-target:/work/target \
    -v one-way-channel-certora-registry:/opt/cargo/registry \
    -v one-way-channel-certora-git:/opt/cargo/git \
    -e LOOP_ITER -e MAX_RULES \
    "$image" "$@"
}

if [ $# -eq 0 ]; then
  run sh /work/certora/local/suite.sh
  exit
fi

status=0
for module in "$@"; do
  echo "== $module"
  run python /work/certora/local/run_local.py /work "$module" || status=1
done
exit "$status"
