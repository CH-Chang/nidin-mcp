#!/usr/bin/env bash
set -euo pipefail

binary=$1
platform=$2
output=$3

root=$(cd "$(dirname "$0")/.." && pwd)
bundle=$(mktemp -d)
unpacked=$(mktemp -d)
trap 'rm -rf "$bundle" "$unpacked"' EXIT

name=$(basename "$binary")
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$root/Cargo.toml" | head -1)

mkdir -p "$bundle/server" "$(dirname "$output")"
cp "$binary" "$bundle/server/$name"
chmod +x "$bundle/server/$name"
cp "$root/LICENSE" "$root/README.md" "$root/DISCLAIMER.md" "$bundle/"
jq --arg version "$version" --arg name "$name" --arg platform "$platform" '
  .version = $version
  | .server.entry_point = "server/\($name)"
  | .server.mcp_config.command = "${__dirname}/server/\($name)"
  | .compatibility.platforms = [$platform]
' "$root/mcpb/manifest.json" > "$bundle/manifest.json"

npx --yes @anthropic-ai/mcpb@2.1.2 validate "$bundle/manifest.json"
npx --yes @anthropic-ai/mcpb@2.1.2 pack "$bundle" "$output"

npx --yes @anthropic-ai/mcpb@2.1.2 unpack "$output" "$unpacked"
node "$root/scripts/smoke-test.mjs" "$unpacked/server/$name"
