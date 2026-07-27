// Runs the Rust build task. In a real integration this is a Turbopack task
// invoked by `next build`; here it is a prebuild step so the same code path
// runs without patching the bundler.
import { createRequire } from 'node:module'
const require = createRequire(import.meta.url)
const { buildRust } = require('../.next-rust/rust.cjs')

const out = await buildRust({
  projectDir: process.cwd(),
  // Not `.next`: `next build` clears it before prerendering, and a
  // statically-rendered page needs the addon *during* that phase.
  distDir: '.next-rust/dist',
  dev: process.env.NODE_ENV !== 'production',
})

if (!out) {
  console.log('[next:rust] no rust/ workspace; nothing to do')
  process.exit(0)
}
console.log(
  `[next:rust] ${out.cached ? 'cached' : 'built'} in ${out.durationMs}ms — ` +
    `${out.manifest.islands.length} islands, ${out.wasm.length} wasm crate(s)`
)
