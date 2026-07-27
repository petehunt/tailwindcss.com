/**
 * App-side glue for the island runtime.
 *
 * `<Island>` is an async Server Component, so a page just writes it inline:
 *
 * ```tsx
 * <Island of={Partners} props={{ sponsors }} />
 * ```
 *
 * It renders the Rust island, fills any declared slots with its `<Island>`
 * children, and returns the markup — no separate `renderIslands` call and no
 * `dangerouslySetInnerHTML` at the call site.
 *
 * The markup does still come back as a string rather than React elements, and
 * that is forced rather than chosen: a slot sits *inside* the Rust element tree,
 * so the HTML on either side of it is unbalanced (`<div class="chart">…` then
 * the slot, then `</div>`). React cannot render half an element, so the pieces
 * have to be joined before they cross back.
 */

import { createRequire } from 'node:module'
import path from 'node:path'

import type { ReactNode } from 'react'

const require = createRequire(import.meta.url)

// eslint-disable-next-line @typescript-eslint/no-require-imports
const islandRuntime = require('../../.next-rust/island.cjs')
// eslint-disable-next-line @typescript-eslint/no-require-imports
const rustRuntime = require('../../.next-rust/rust.cjs')

const {
  collectMany,
  createContext,
  Island: IslandMarker,
  MemorySegmentCache,
  renderRegion,
  serializeSnapshot,
} = islandRuntime

/** One cache per server process; keyed on build id + island id + props. */
const cache = new MemorySegmentCache(2000)

const buildId = process.env.NEXT_BUILD_ID ?? 'dev'

function addon() {
  return rustRuntime.requireAddon(path.resolve(process.cwd(), '.next-rust/dist'))
}

function context() {
  // The SSR renderer comes from the island bundle, which owns a React that can
  // run hooks; the RSC layer's cannot. Only slot fills need it, so a slotless
  // island never touches it.
  const { ssrClient } = require('../../.next-rust/islands-ssr.cjs')
  return createContext(addon(), buildId, cache, ssrClient)
}

export interface IslandProps {
  of: { kind: 'server' | 'client'; id: string }
  props?: Record<string, unknown>
  /** Names the slot this island fills in its parent. */
  slot?: string
  hydrate?: string
  children?: ReactNode
}

/**
 * Renders one island inline.
 *
 * Children are `<Island>` elements filling declared slots. React never renders
 * them itself — they are inspected as unrendered elements and handed to the
 * island renderer, which is what lets a fill receive props Rust computed.
 */
export async function Island(props: IslandProps) {
  // `collectMany` walks unrendered elements, so wrapping this one in a marker
  // gives the renderer the same tree shape it had before.
  const [node] = collectMany(<IslandMarker {...props} />)
  if (!node) return null

  const { html } = await renderRegion([{ containerId: props.of.id, node }], context(), {
    // A single island has nothing to interleave with, so the streaming
    // machinery would cost more than it saves.
    forceInline: true,
  })

  return <div dangerouslySetInnerHTML={{ __html: html }} />
}

/**
 * Renders several islands as one batch.
 *
 * Only worth reaching for when islands should stream: a batch flushes each one
 * as it completes rather than waiting for the slowest. For a page that renders
 * islands inline, `<Island>` is the ergonomic form.
 */
export async function renderIslands(
  children: ReactNode,
  opts: { userAgent?: string | null; forceInline?: boolean } = {}
): Promise<{ html: string; inline: boolean }> {
  const nodes = collectMany(children)
  const items = nodes.map((node: unknown, i: number) => ({ containerId: `r${i}`, node }))

  return renderRegion(items, context(), {
    userAgent: opts.userAgent,
    forceInline: opts.forceInline,
    inlineBelow: 2,
  })
}

export function storeSnapshot(values: Record<string, unknown>): string {
  return serializeSnapshot(values)
}

export { islandRuntime }
