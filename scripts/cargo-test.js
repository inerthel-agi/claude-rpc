#!/usr/bin/env node
'use strict';

const { spawnSync } = require('node:child_process');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

// Minimum patched versions for advisories found in the locked dependency graph.
const minimumSafe = {
  anyhow: '1.0.103',
  'event-listener': '5.4.2',
  'quick-xml': '0.41.0',
  rustls: '0.23.45',
  tar: '0.4.46',
};
const srcTauri = path.join(__dirname, '..', 'src-tauri');
const lock = fs.readFileSync(path.join(srcTauri, 'Cargo.lock'), 'utf8');
const packages = lock.split('[[package]]').slice(1).map((entry) => ({
  name: entry.match(/^name = "([^"]+)"/m)?.[1],
  version: entry.match(/^version = "([^"]+)"/m)?.[1],
}));
const compare = (left, right) => {
  const a = left.split('.').map(Number);
  const b = right.split('.').map(Number);
  for (let i = 0; i < 3; i += 1) {
    if (a[i] !== b[i]) return a[i] - b[i];
  }
  return 0;
};
for (const [name, minimum] of Object.entries(minimumSafe)) {
  const versions = packages.filter((entry) => entry.name === name).map((entry) => entry.version);
  // A crate that left the lock is no longer in the build, so it cannot be vulnerable.
  if (versions.length === 0) {
    console.log(`[cargo-test] ${name} is not in Cargo.lock: nothing to check`);
    continue;
  }
  assert(versions.every((version) => compare(version, minimum) >= 0),
    `${name} must be at least ${minimum}; locked: ${versions.join(', ')}`);
}

// CARGO overrides the cargo on PATH; the rustup proxy on PATH is the default.
const cargo = process.env.CARGO || 'cargo';
const result = spawnSync(cargo, ['test', '--locked'], {
  cwd: srcTauri,
  stdio: 'inherit',
});
if (result.error) {
  console.error(`[cargo-test] cannot run ${cargo}: ${result.error.message}`);
  process.exit(1);
}

process.exit(result.status ?? 1);
