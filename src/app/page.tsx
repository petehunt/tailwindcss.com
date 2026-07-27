/**
 * The homepage, structurally identical to the canary version.
 *
 * Section-for-section the same content, so the two are comparable. What differs
 * is who renders each section:
 *
 *   - **Rust islands** for markup-over-data: the sponsor list and the footer
 *     sitemap. These never become React elements, so they cost no Flight
 *     payload and no client bytes.
 *   - **React** for everything image-heavy or animated. `next/image` binds its
 *     optimization to the JS build graph — a Rust island cannot produce a
 *     `/_next/image?...` URL — so image-dense sections stay where the optimizer
 *     can see them.
 */

import { FooterMeta } from '@/components/footer'
import GridContainer from '@/components/grid-container'
import { Header } from '@/components/header'
import IslandBoot from '@/components/islands/boot'
import { ExplainerDemo } from '@/components/home/explainer-section'
import Hero from '@/components/home/hero'
import TailwindUiSection from '@/components/home/tailwind-ui-section'
import { WhyTailwindBento } from '@/components/home/why-tailwind-css-section'
import { Island, renderIslands, storeSnapshot } from '@/lib/islands'
import { getHomepageSponsors } from '@/lib/sponsors'
import {
  BuildAnything,
  Explainer,
  FooterSitemap,
  Partners,
  WhyTailwind,
} from '../../rust/generated/islands'

export const revalidate = 60

export default async function Home() {
  const sponsors = getHomepageSponsors().map((s: any) => ({
    name: s.name,
    href: s.href ?? '/partners',
    tier: 'partner',
  }))

  // Deliberately no `headers()` here. Reading a request header opts the route
  // out of static rendering, which would make this page re-render on every
  // request while the React version it is compared against is ISR-cached.
  // Crawler mode needs the user agent, so it belongs on the streaming path,
  // not on a page that can be prerendered.
  // Both islands render in one batch, so a slow one does not delay a fast one.
  const { html: partnersHtml } = await renderIslands(
    <Island of={Partners} props={{ sponsors }} />,
    { forceInline: true }
  )
  const { html: footerHtml } = await renderIslands(<Island of={FooterSitemap} />, { forceInline: true })
  // 14 `next/image` logos, rendered by Rust through the same optimizer.
  const { html: buildAnythingHtml } = await renderIslands(<Island of={BuildAnything} />, {
    forceInline: true,
  })
  const { html: explainerHtml } = await renderIslands(<Island of={Explainer} />, {
    forceInline: true,
  })
  const { html: whyTailwindHtml } = await renderIslands(<Island of={WhyTailwind} />, {
    forceInline: true,
  })

  return (
    <div className="max-w-screen overflow-x-hidden">
      <div className="fixed inset-x-0 top-0 z-10 border-b border-black/5 dark:border-white/10">
        <Header />
      </div>
      <div className="grid min-h-dvh grid-cols-1 grid-rows-[1fr_1px_auto_1px_auto] justify-center pt-14.25 [--gutter-width:2.5rem] md:-mx-4 md:grid-cols-[var(--gutter-width)_minmax(0,var(--breakpoint-2xl))_var(--gutter-width)] lg:mx-0">
        {/* Candy cane */}
        <div className="col-start-1 row-span-full row-start-1 hidden border-x border-x-(--pattern-fg) bg-[repeating-linear-gradient(315deg,var(--pattern-fg)_0,var(--pattern-fg)_1px,transparent_0,transparent_50%)] bg-size-[10px_10px] bg-fixed [--pattern-fg:var(--color-black)]/5 md:block dark:[--pattern-fg:var(--color-white)]/10"></div>

        <div className="grid gap-24 pb-24 text-gray-950 sm:gap-40 md:pb-40 dark:text-white">
          <Hero />
          {/* Rust island: a list of sponsors is markup over data. */}
          <div dangerouslySetInnerHTML={{ __html: partnersHtml }} />
          {/* Rust island for the section chrome; the bento grid stays React. */}
          <div dangerouslySetInnerHTML={{ __html: whyTailwindHtml }} />
          <WhyTailwindBento />
          {/* Rust island for the section chrome; the animated demo stays React. */}
          <div dangerouslySetInnerHTML={{ __html: explainerHtml }} />
          <ExplainerDemo />
          {/* Rust island: a logo wall is markup over image metadata. */}
          <div dangerouslySetInnerHTML={{ __html: buildAnythingHtml }} />
          <TailwindUiSection />
        </div>

        {/* Candy cane */}
        <div className="row-span-full row-start-1 hidden border-x border-x-(--pattern-fg) bg-[repeating-linear-gradient(315deg,var(--pattern-fg)_0,var(--pattern-fg)_1px,transparent_0,transparent_50%)] bg-size-[10px_10px] bg-fixed [--pattern-fg:var(--color-black)]/5 md:col-start-3 md:block dark:[--pattern-fg:var(--color-white)]/10"></div>

        <GridContainer className="col-start-1 row-start-3 md:col-start-2">
          {/* Rust island: the sitemap is a static link table. */}
          <div dangerouslySetInnerHTML={{ __html: footerHtml }} />
        </GridContainer>

        <div className="col-start-1 row-start-5 grid md:col-start-2">
          <FooterMeta className="px-4 md:px-6 lg:px-8" />
        </div>
      </div>
      <div className="fixed!" aria-hidden="true">
        <input type="text" tabIndex={-1} />
      </div>
      <div dangerouslySetInnerHTML={{ __html: storeSnapshot({}) }} />
      <IslandBoot />
    </div>
  )
}
