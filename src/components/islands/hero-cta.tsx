'use client'


/**
 * Fills the hero's `cta` slot.
 *
 * `docsHref` and `starCount` are computed by Rust and arrive through the slot
 * descriptor — this component never fetches them. That is the direction that
 * matters: Rust renders first, so a fill can depend on what Rust computed.
 */

import { useState } from 'react'

export interface HeroCtaProps {
  docsHref: string
  starCount: number
}

export default function HeroCta({ docsHref, starCount }: HeroCtaProps) {
  const [open, setOpen] = useState(false)

  return (
    <div className="flex flex-wrap items-center gap-4">
      <a
        href={docsHref}
        className="rounded-full bg-gray-950 px-4 py-2 text-sm/7 font-medium text-white hover:bg-gray-800 dark:bg-white dark:text-gray-950 dark:hover:bg-gray-200"
      >
        Get started
      </a>
      <button
        type="button"
        onClick={() => setOpen((v) => !v)}
        className="rounded-full px-4 py-2 text-sm/7 font-medium text-gray-950 ring ring-gray-950/10 hover:bg-gray-950/5 dark:text-white dark:ring-white/15 dark:hover:bg-white/5"
      >
        Quick search…
      </button>
      <span className="font-mono text-xs/6 tracking-widest text-gray-500 uppercase dark:text-gray-400">
        {starCount.toLocaleString()} stars
      </span>
      {open ? (
        <div className="w-full rounded-lg bg-gray-950/5 p-4 text-sm/6 dark:bg-white/10">
          Search is a client island: it hydrates on load, and the rest of the hero never
          becomes JavaScript.
        </div>
      ) : null}
    </div>
  )
}
