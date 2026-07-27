/**
 * `/feeds/{format}` — dispatched to the Rust route handler.
 *
 * In a landed integration `rust/server/src/feeds.rs` would sit in the routing
 * table beside `route.ts` and this file would not exist; the build already
 * detects a collision between the two. Until the router itself knows about
 * `route.rs`, this shim is what hands the request over — it does no work of its
 * own beyond translating between `Request`/`Response` and the wire format.
 */

import path from 'node:path'
import { createRequire } from 'node:module'

const require = createRequire(import.meta.url)
// eslint-disable-next-line @typescript-eslint/no-require-imports
const { requireAddon } = require('../../../../.next-rust/rust.cjs')

export async function generateStaticParams() {
  return [{ format: 'feed.xml' }, { format: 'feed.json' }, { format: 'atom.xml' }]
}

export async function GET(
  _request: Request,
  { params }: { params: Promise<{ format: string }> }
) {
  const addon = requireAddon(path.resolve(process.cwd(), '.next-rust/dist'))

  // The format comes from `params`, not `request.url`. Reading the request
  // would opt this route out of static rendering, and the React route it
  // replaces is prerendered — the comparison has to hold that constant.
  const { format } = await params

  const wire = JSON.stringify({
    method: 'GET',
    url: `/feeds/${format}`,
    headers: [],
    body: null,
  })

  const res = JSON.parse(await addon.handleRoute('/feeds/{format}', 'GET', wire))
  const body = res.body ? Buffer.from(res.body, 'base64') : null

  return new Response(body, {
    status: res.status,
    headers: Object.fromEntries(res.headers),
  })
}
