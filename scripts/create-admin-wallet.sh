#!/usr/bin/env bash
set -euo pipefail

NAME="${1:-dsusd-admin}"
CLI="${TERRA_CLI:-terrada}"

if ! command -v "$CLI" >/dev/null 2>&1; then
  echo "${CLI} was not found. Install the CLI for the selected Terra network first." >&2
  exit 1
fi

if "$CLI" keys show "$NAME" -a >/dev/null 2>&1; then
  echo "Wallet already exists: $NAME"
else
  echo "Creating $NAME in the local OS keyring. The mnemonic is shown once by the CLI; store it offline."
  "$CLI" keys add "$NAME"
fi

echo "Admin address:"
"$CLI" keys show "$NAME" -a
