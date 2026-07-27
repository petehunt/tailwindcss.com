/**
 * Browser entry for the island runtime.
 *
 * Island components are ordinary modules, not RSC `'use client'` modules: the
 * island runtime does its own `hydrateRoot` per container, so it needs the real
 * component on both sides rather than a client reference.
 */

import { register, start } from '../../../.next-rust/island-src/client'

register('hero-cta', () => import('./hero-cta'))
register('class-demo', () => import('./class-demo'))

start()
