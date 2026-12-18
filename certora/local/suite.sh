#!/usr/bin/env sh
# Run all channel rule modules in one prover container. prove.sh starts this script when it gets no module.
# withdrawal runs in parallel with invariant_rules, funding and closing, which run one after the other.
# The number of rules that run at the same time comes from the CPUs and the memory of the container:
# one rule for each 2 CPUs and each 1.5 GiB, the smaller of the two. MAX_RULES, if set, gives this number.
# withdrawal gets two thirds of these rules, and the other modules get the rest.
# Each module builds into its own target directory. Thus, the parallel builds do not write to the same wasm.
# The output of each module goes to certora_out/<module>/run.log. The exit code is 1 if a module does not pass.
set -u

cpus=$(nproc)
# A container memory limit, if there is one. Otherwise the memory of the Docker VM.
mem_mib=$(awk '/^MemTotal:/ {print int($2 / 1024)}' /proc/meminfo)
limit=$(cat /sys/fs/cgroup/memory.max 2>/dev/null || echo max)
if [ "$limit" != max ] && [ $((limit / 1048576)) -lt "$mem_mib" ]; then
  mem_mib=$((limit / 1048576))
fi
total=${MAX_RULES:-$(( cpus / 2 < mem_mib / 1536 ? cpus / 2 : mem_mib / 1536 ))}
[ "$total" -ge 2 ] || total=2
withdrawal_rules=$((total * 2 / 3))
other_rules=$((total - withdrawal_rules))
echo "== $cpus CPUs, $mem_mib MiB. Rules at the same time: withdrawal $withdrawal_rules, other modules $other_rules"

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
run withdrawal "$withdrawal_rules" &
withdrawal=$!
(
  status=0
  run invariant_rules "$other_rules" || status=1
  run funding "$other_rules" || status=1
  run closing "$other_rules" || status=1
  exit "$status"
) &
others=$!

status=0
wait "$withdrawal" || status=1
wait "$others" || status=1
echo "== suite: exit code $status, $(($(date +%s) - begin)) s"
exit "$status"
