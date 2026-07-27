/**
 * Exercises the parts of the island system the homepage does not.
 *
 * The homepage is kept content-identical to canary for benchmarking, which
 * means every island on it is slotless — nothing there hydrates. This page has
 * the two cases that matter: a Rust island whose slot is filled by React on
 * `client:load`, and one that fills on `client:visible` from below the fold.
 */

import IslandBoot from '@/components/islands/boot'
import { clientIslandFor } from '@/lib/client-islands'
import { Island, storeSnapshot } from '@/lib/islands'
import { FeatureGrid, Hero } from '../../../rust/generated/islands'

export const dynamic = 'force-static'

const HeroCta = clientIslandFor('hero-cta')
const ClassDemo = clientIslandFor('class-demo')

const FEATURES = [
  { title: 'Utility classes', body: 'Style elements directly in your markup.' },
  { title: 'Responsive design', body: 'Every utility takes a breakpoint prefix.' },
  { title: 'Dark mode', body: 'A dark: prefix on any utility.' },
]

export default async function IslandTest() {
  return (
    <div className="mx-auto max-w-5xl px-6 py-16">
      <h1 className="text-2xl font-medium">Island hydration test</h1>

      {/* Rust computes docsHref and starCount; the fill supplies nothing. */}
      <Island
        of={Hero}
        props={{
          headline: 'Rapidly build modern websites without ever leaving your HTML.',
          subhead: 'A utility-first CSS framework packed with classes like',
          utilities: ['flex', 'pt-4', 'text-center'],
        }}
      >
        <Island of={HeroCta} slot="cta" hydrate="client:load" />
      </Island>

      {/* Pushed below the fold so client:visible is actually deferred. */}
      <div style={{ height: '150vh' }} aria-hidden="true" />

      <Island
        of={FeatureGrid}
        props={{
          eyebrow: 'Why Tailwind CSS',
          heading: 'It is not about the classes.',
          features: FEATURES,
        }}
      >
        <Island of={ClassDemo} slot="demo" hydrate="client:visible" />
      </Island>

      <div dangerouslySetInnerHTML={{ __html: storeSnapshot({}) }} />
      <IslandBoot />
    </div>
  )
}
