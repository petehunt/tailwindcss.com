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
/**
 * True when this process is running behind the Rust edge.
 *
 * The edge sets it on the upstream it starts, so the page can emit a
 * placeholder and let the edge fill it. That keeps island markup out of Node
 * entirely — out of the render, out of the Flight payload, and out of the
 * double-serialization it currently causes.
 */
const BEHIND_EDGE = process.env.NEXT_RUST_EDGE === '1'

/** Marker the edge substitutes. Empty, so it cannot shift layout if unfilled. */
function placeholder(id: string, props: unknown) {
  const encoded = Buffer.from(JSON.stringify(props ?? {})).toString('base64')
  return <div data-rust-island={id} data-rust-props={encoded} />
}

export async function Island(props: IslandProps) {
  if (BEHIND_EDGE && props.of.kind === 'server' && !props.children) {
    // No slots to fill, so nothing here needs React. The edge renders it.
    return placeholder(props.of.id, props.props)
  }

  // `collectMany` walks unrendered elements, so wrapping this one in a marker
  // gives the renderer the same tree shape it had before.
  const [node] = collectMany(<IslandMarker {...props} />)
  if (!node) return null

  // BigPipe by default: a placeholder flushes in document order and the island
  // arrives after it as a <template> that an inline script moves into place.
  // Measured CLS is identical to inlining (0.00018 either way) because the swap
  // happens during parse, before first paint. `NEXT_ISLAND_INLINE=1` forces the
  // old behaviour; crawler mode already inlines on its own.
  const { html } = await renderRegion([{ containerId: props.of.id, node }], context(), {
    forceInline: process.env.NEXT_ISLAND_INLINE === '1',
    inlineBelow: 0,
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

// `collectMany` identifies island elements by a `Symbol.for` tag rather than by
// reference, so that a bundler instantiating the module twice does not break
// it. This component is a different function from the runtime's marker, so it
// has to carry the same tag or its children are not recognised as slot fills.
;(Island as unknown as Record<symbol, boolean>)[Symbol.for('next.island.component')] = true

export function storeSnapshot(values: Record<string, unknown>): string {
  return serializeSnapshot(values)
}

export { islandRuntime }
