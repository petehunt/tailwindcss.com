/**
 * App-side glue for the island runtime.
 *
 * In a landed integration this lives inside the framework and a page just
 * returns `<Island>` elements. Here the page calls `renderIslands` explicitly,
 * which keeps the same semantics — Rust first, slots second, completion-order
 * flush — without patching Next's renderer.
 */

import { createRequire } from 'node:module'
import path from 'node:path'

const require = createRequire(import.meta.url)

// eslint-disable-next-line @typescript-eslint/no-require-imports
const islandRuntime = require('../../.next-rust/island.cjs')
// eslint-disable-next-line @typescript-eslint/no-require-imports
const rustRuntime = require('../../.next-rust/rust.cjs')

const {
  collectMany,
  createContext,
  Island,
  MemorySegmentCache,
  renderRegion,
  serializeSnapshot,
} = islandRuntime

export { Island }

/** One cache per server process; keyed on build id + island id + props. */
const cache = new MemorySegmentCache(2000)

let buildId = process.env.NEXT_BUILD_ID ?? 'dev'

function addon() {
  return rustRuntime.requireAddon(path.resolve(process.cwd(), '.next-rust/dist'))
}

export interface RenderResult {
  html: string
  inline: boolean
  hydration: unknown[]
}

/**
 * Renders an `<Island>` tree.
 *
 * `userAgent` decides streaming vs inline: crawlers get document-order output
 * with no repositioning script, because out-of-order flushing depends on JS
 * that a crawler will not run.
 */
export async function renderIslands(
  children: React.ReactNode,
  opts: { userAgent?: string | null; forceInline?: boolean } = {}
): Promise<RenderResult> {
  const nodes = collectMany(children)
  // The SSR renderer comes from the island bundle, which owns a React that can
  // run hooks; the RSC layer's cannot.
  const { ssrClient } = require('../../.next-rust/islands-ssr.cjs')
  const ctx = createContext(addon(), buildId, cache, ssrClient)

  const items = nodes.map((node: unknown, i: number) => ({
    containerId: `r${i}`,
    node,
  }))

  const { html, inline } = await renderRegion(items, ctx, {
    userAgent: opts.userAgent,
    forceInline: opts.forceInline,
    // Below this count the streaming machinery costs more than it saves, and
    // inline output also happens to work without JavaScript.
    inlineBelow: 2,
  })

  return { html, inline, hydration: [] }
}

export function storeSnapshot(values: Record<string, unknown>): string {
  return serializeSnapshot(values)
}

export { islandRuntime }
