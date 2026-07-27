/**
 * Server bundle of the island components, with its own React.
 *
 * Built outside Turbopack's graph on purpose. A Server Component may not import
 * a module that uses hooks, and the RSC layer's React has no `useState` — so
 * both the components and the renderer that runs them live here, bundled with
 * the full React build. A landed integration would use Next's existing SSR
 * layer, which already has both.
 */

import type { ComponentType } from 'react'
import { createElement } from 'react'
import { renderToString } from 'react-dom/server'

import ClassDemo from './class-demo'
import HeroCta from './hero-cta'

export const components: Record<string, ComponentType<any>> = {
  'hero-cta': HeroCta,
  'class-demo': ClassDemo,
}

export function ssrClient(component: ComponentType<any>, props: unknown): string {
  return renderToString(createElement(component, props as any))
}
