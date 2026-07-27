'use client'


/**
 * Fills the feature grid's `demo` slot.
 *
 * `classes` is pre-tokenized by Rust, so this island starts with the answer
 * instead of parsing during hydration. It hydrates `client:visible` because it
 * is below the fold on every viewport that matters.
 */

import { useState } from 'react'

export interface DemoProps {
  classes: string[]
  exampleHtml: string
}

export default function ClassDemo({ classes, exampleHtml }: DemoProps) {
  const [selected, setSelected] = useState(0)

  return (
    <div className="rounded-xl bg-gray-950/5 p-4 dark:bg-white/10">
      <div className="flex flex-wrap gap-2">
        {classes.map((c, i) => (
          <button
            key={c}
            type="button"
            onClick={() => setSelected(i)}
            className={
              'rounded-full px-3 py-1 font-mono text-xs/6 ' +
              (i === selected
                ? 'bg-sky-500 text-white'
                : 'bg-white text-gray-700 dark:bg-gray-950 dark:text-gray-300')
            }
          >
            {c}
          </button>
        ))}
      </div>
      <pre className="mt-4 overflow-x-auto rounded-lg bg-gray-950 p-4 text-xs/6 text-gray-50">
        <code>{exampleHtml}</code>
      </pre>
    </div>
  )
}
