#!/usr/bin/env sh
# Run all channel rule modules in one prover container. prove.sh starts this script when it gets no module.
# withdrawal runs with MAX_RULES=6. At the same time, invariant_rules, funding and closing run one after the other with MAX_RULES=3.
# Each module builds into its own target directory. Thus, the parallel builds do not write to the same wasm.
# The output of each module goes to certora_out/<module>/run.log. The exit code is 1 if a module does not pass.
set -u

run() { # module max_rules
  start=$(date +%s)
  mkdir -p "/work/certora_out/$1"
  MAX_RULES=$2 CARGO_TARGET_DIR="/work/target/suite-$1" \
    python /work/certora/local/run_local.py /work "$1" >"/work/certora_out/$1/run.log" 2>&1
  code=$?
  echo "== $1: exit code $code, $(($(date +%s) - start)) s"
  cat "/work/certora_out/$1/run.log"
  return "$code"
}

begin=$(date +%s)
run withdrawal 6 &
withdrawal=$!
(
  status=0
  run invariant_rules 3 || status=1
  run funding 3 || status=1
  run closing 3 || status=1
  exit "$status"
) &
others=$!

status=0
wait "$withdrawal" || status=1
wait "$others" || status=1
echo "== suite: exit code $status, $(($(date +%s) - begin)) s"
exit "$status"
