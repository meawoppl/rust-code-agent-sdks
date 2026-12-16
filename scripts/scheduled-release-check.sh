#!/usr/bin/env bash
# Run after preparing the provider binaries and live harnesses on the scheduler host.
set -eu
cd "$(dirname "$0")/.."

run() {
    local stage=$1
    shift
    printf 'Starting %s\n' "$stage"
    if "$@"; then
        printf 'Passed %s\n' "$stage"
    else
        local status=$?
        printf 'Failed %s (exit %d)\n' "$stage" "$status" >&2
        exit "$status"
    fi
}

run workspace cargo test --locked --workspace
run pi cargo test --locked -p pi-codes --features integration-tests
run claude cargo test --locked -p claude-codes --features integration-tests --test integration_tests --test subagent_wrapping_tests
run codex cargo test --locked -p codex-codes --features integration-tests --test live_client_tests -- --test-threads=1
run antigravity cargo test --locked -p antigravity-codes --features integration-tests --lib --test integration_tests
run opencode cargo test --locked -p opencode-codes --features 'integration-tests server' --lib --test integration_tests
run muse cargo test --locked -p muse-codes --features integration-tests
run muse-wirecheck timeout 900 cargo run --locked -q -p wirecheck -- run muse
printf 'All eight release check commands passed.\n'
