'use client'

/**
 * Boots the island runtime inside Next's own client graph.
 *
 * This was previously a standalone esbuild bundle loaded with a
 * `<script type="module">`. That worked, but it carried its own copy of React
 * and ReactDOM — 70 kB gzipped for a runtime that is 1.3 kB — because nothing
 * told esbuild the page already had them. Registering here instead means Next
 * bundles it and the islands share the React chunks the app has already loaded.
 */

import { useEffect } from 'react'

import { register, start } from '../../../.next-rust/island-src/client'

let booted = false

export default function IslandBoot() {
  useEffect(() => {
    // The runtime installs a global chunk handler and walks the document, so
    // it must run once per page, not once per mount.
    if (booted) return
    booted = true

    register('hero-cta', () => import('./hero-cta'))
    register('class-demo', () => import('./class-demo'))
    start()
  }, [])

  return null
}
