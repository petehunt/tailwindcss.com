/**
 * Watches the Rust workspace and rebuilds on change.
 *
 * Stands in for the Turbopack task integration that M0 describes. The pieces
 * that make it feel live already exist: the addon loader re-requires the `.node`
 * file when its mtime changes, so a rebuilt island is picked up on the next
 * request without restarting `next dev`.
 *
 * What it cannot do is invalidate Next's module graph, so a change to the
 * *generated* TypeScript (a new island, a changed prop type) still needs a dev
 * server restart. Island bodies — the thing you actually iterate on — do not.
 */

import { spawn } from 'node:child_process'
import fs from 'node:fs'
import path from 'node:path'

const ROOT = process.cwd()
const WATCH = ['rust/server/src', 'rust/shared/src', 'rust/client/src', 'rust/edge/src']
const DEBOUNCE_MS = 120

let building = false
let queued = false

function build() {
  if (building) {
    queued = true
    return
  }
  building = true

  const started = Date.now()
  const child = spawn('node', ['scripts/rust-build.mjs'], {
    cwd: ROOT,
    stdio: ['ignore', 'pipe', 'pipe'],
    env: process.env,
  })

  let out = ''
  child.stdout.on('data', (d) => (out += d))
  child.stderr.on('data', (d) => (out += d))

  child.on('close', (code) => {
    building = false
    const ms = Date.now() - started
    if (code === 0) {
      // The addon's mtime changed, so the next request re-requires it. Nothing
      // to signal to the dev server.
      const summary = out.trim().split('\n').filter(Boolean).pop() ?? 'rebuilt'
      process.stdout.write(`\x1b[32m✓\x1b[0m ${summary} \x1b[2m(${ms}ms)\x1b[0m\n`)
    } else {
      // cargo already prints file:line diagnostics; passing them through
      // verbatim is what makes a Rust error read like a Next error.
      process.stdout.write(`\x1b[31m✗ rust build failed\x1b[0m\n${out}\n`)
    }
    if (queued) {
      queued = false
      build()
    }
  })
}

let timer = null
function onChange(file) {
  if (!file || !file.endsWith('.rs')) return
  clearTimeout(timer)
  timer = setTimeout(build, DEBOUNCE_MS)
}

for (const dir of WATCH) {
  const full = path.join(ROOT, dir)
  if (!fs.existsSync(full)) continue
  fs.watch(full, { recursive: true }, (_event, file) => onChange(file))
  process.stdout.write(`\x1b[2mwatching ${dir}\x1b[0m\n`)
}

process.stdout.write('\x1b[2mediting an island body reloads on the next request; ')
process.stdout.write('adding one needs a dev server restart\x1b[0m\n')

build()
