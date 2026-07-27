/**
 * Client island descriptors.
 *
 * The components are pulled from a prebuilt server bundle rather than imported
 * directly: a Server Component may not import a module that uses hooks, and the
 * RSC layer only ever sees a client *reference* for a `'use client'` module.
 * The renderer needs the implementation to SSR it.
 */

import { createRequire } from 'node:module'

const require = createRequire(import.meta.url)
// eslint-disable-next-line @typescript-eslint/no-require-imports
const { clientIsland } = require('../../.next-rust/island.cjs')
// eslint-disable-next-line @typescript-eslint/no-require-imports
const { components } = require('../../.next-rust/islands-ssr.cjs')

const cache = new Map<string, unknown>()

/** `id` keys the hydration manifest, so it must be stable across builds. */
export function clientIslandFor(id: 'hero-cta' | 'class-demo') {
  let found = cache.get(id)
  if (!found) {
    found = clientIsland(components[id], { id })
    cache.set(id, found)
  }
  return found as any
}
