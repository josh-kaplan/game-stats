#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")" && pwd)"
cd "$ROOT_DIR"

LOGFILE="$ROOT_DIR/deploy.log"
: > "$LOGFILE"

# Helper for logging
log() {
  echo "[$(date -u +%Y-%m-%dT%H:%M:%SZ)] $*" | tee -a "$LOGFILE"
}


# Source optional overrides
if [ -f "$ROOT_DIR/deploy_vars.sh" ]; then
  # shellcheck disable=SC1091
  source "$ROOT_DIR/deploy_vars.sh"
fi

LOCAL_BINARY_PATH="./target/aarch64-unknown-linux-musl/release/the-52-game"
if [ ! -f "$LOCAL_BINARY_PATH" ]; then
  log "ERROR: binary not found at $LOCAL_BINARY_PATH"
  log "Build a static aarch64 binary first (see README) or edit deploy_vars.sh."
  exit 2
fi
log "Found binary: $LOCAL_BINARY_PATH"

# INIT
log "Running terraform init..."
terraform -chdir=./infr init 2>&1 | tee -a "$LOGFILE"

# APPLY
log "Running terraform apply..."
#terraform -chdir=./infr plan -var-file=deploy.tfvars 2>&1 | tee -a "$LOGFILE"
terraform -chdir=./infr apply -var-file=deploy.tfvars -auto-approve 2>&1 | tee -a "$LOGFILE"


log "Terraform apply completed. Capturing outputs..."

# Get outputs as JSON and parse
TF_OUTPUT_JSON=$(terraform -chdir=./infr output -json)
INSTANCE_IP=$(echo "$TF_OUTPUT_JSON" | jq -r '.instance_public_ip.value')
GAME_OUTPUT_PATH="/home/${TF_SSH_USER:-ec2-user}/game-output.txt"
PRIVATE_KEY_PATH="./infr/deploy_key.pem"
log "Instance IP: $INSTANCE_IP"
log "Game output path: $GAME_OUTPUT_PATH"
log "Private key path: $PRIVATE_KEY_PATH"

# Fetch remote output via ssh (allow some retries)
REMOTE_OUTFILE="$ROOT_DIR/game-output-remote.txt"

log "Attempting to SSH to instance to retrieve game output..."
# Wait until SSH is available (max 120 seconds)
for i in {1..24}; do
  if ssh -o BatchMode=yes -o StrictHostKeyChecking=no -i "$PRIVATE_KEY_PATH" "${TF_SSH_USER:-ec2-user}"@"$INSTANCE_IP" "echo ok" 2>/dev/null; then
    log "SSH reachable"
    break
  fi
  log "Waiting for SSH... ($i/24)"
  sleep 5
done

log "Waiting for game output file to have content ..."
N=30 # max wait time: N*10s = 300s
for ((i=1; i<=N; i++)); do # number of 10s intervals to wait 
  FILE_SIZE=$(ssh -o StrictHostKeyChecking=no -i "$PRIVATE_KEY_PATH" "${TF_SSH_USER:-ec2-user}"@"$INSTANCE_IP" "sudo stat -c%s $GAME_OUTPUT_PATH 2>/dev/null || echo 0")
  if [ "$FILE_SIZE" -gt 200 ]; then
    log "Game output file has $FILE_SIZE bytes, retrieving..."
    sleep 5
    break
  fi
  log "Waiting for game output... ($i/$N, file size: $FILE_SIZE)"
  sleep 10
done

log "Retrieving $GAME_OUTPUT_PATH to $REMOTE_OUTFILE"
ssh -o StrictHostKeyChecking=no -i "$PRIVATE_KEY_PATH" "${TF_SSH_USER:-ec2-user}"@"$INSTANCE_IP" "sudo cat $GAME_OUTPUT_PATH" > "$REMOTE_OUTFILE" 2>&1 || log "Failed to fetch remote output via SSH"

log "Running terraform destroy..."
terraform -chdir=./infr destroy -var-file=deploy.tfvars -auto-approve 2>&1 | tee -a "$LOGFILE"

log "Destroy completed. Logs in $LOGFILE and remote output in $REMOTE_OUTFILE"

exit 0
