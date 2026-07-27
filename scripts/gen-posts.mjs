/**
 * Extracts blog post metadata for the Rust feed route.
 *
 * The React route gets this by `import()`ing each MDX module and reading its
 * `export const meta`, which means booting the MDX pipeline for 64 files just
 * to serialize three feeds. The metadata is static, so this reads it once at
 * build time instead and emits Rust constants.
 *
 * Parsing is deliberately shallow — enough for the `meta` object these files
 * actually contain — and it reports anything it cannot read rather than
 * silently dropping a post from the feed.
 */

import fs from 'node:fs'
import path from 'node:path'

/** `title: "..."` / `date: "..."` at the top level of the meta object. */
function stringField(src, key) {
  const re = new RegExp(`^\\s*${key}:\\s*(["'\`])([\\s\\S]*?)\\1\\s*,?\\s*$`, 'm')
  return re.exec(src)?.[2] ?? null
}

/** `authors: [adamwathan, bradlc]` -> identifier list. */
function authorIdents(src) {
  const m = /^\s*authors:\s*\[([^\]]*)\]/m.exec(src)
  if (!m) return []
  return m[1]
    .split(',')
    .map((s) => s.trim())
    .filter(Boolean)
}

function parseAuthors(file) {
  const src = fs.readFileSync(file, 'utf8')
  const out = {}
  const re = /export const (\w+)\s*=\s*\{([\s\S]*?)\}\s*satisfies Author/g
  let m
  while ((m = re.exec(src))) {
    out[m[1]] = {
      name: stringField(m[2], 'name') ?? m[1],
      twitter: stringField(m[2], 'twitter') ?? '',
    }
  }
  return out
}

function rustStr(s) {
  return JSON.stringify(s ?? '')
}

function main() {
  const [blogDir, authorsFile, outRs] = process.argv.slice(2)
  if (!blogDir || !authorsFile || !outRs) {
    console.error('usage: gen-posts.mjs <blog-dir> <authors.ts> <out.rs>')
    process.exit(1)
  }

  const authors = parseAuthors(authorsFile)
  const dirs = fs
    .readdirSync(blogDir, { withFileTypes: true })
    .filter((d) => d.isDirectory() && fs.existsSync(path.join(blogDir, d.name, 'index.mdx')))
    .map((d) => d.name)
    .sort()
    .reverse() // slugs are date-prefixed; newest first, as the feed wants

  const posts = []
  const skipped = []

  for (const slug of dirs) {
    const src = fs.readFileSync(path.join(blogDir, slug, 'index.mdx'), 'utf8')
    const start = src.indexOf('export const meta')
    if (start === -1) {
      skipped.push(`${slug}: no meta export`)
      continue
    }
    const meta = src.slice(start, src.indexOf('\n};', start) + 3)

    const title = stringField(meta, 'title')
    const date = stringField(meta, 'date')
    if (!title || !date) {
      skipped.push(`${slug}: missing ${!title ? 'title' : 'date'}`)
      continue
    }
    // `private: true` posts are excluded from the feed by the React route.
    if (/^\s*private:\s*true/m.test(meta)) continue

    posts.push({
      slug,
      title,
      description: stringField(meta, 'description') ?? '',
      date,
      authors: authorIdents(meta).map((id) => authors[id] ?? { name: id, twitter: '' }),
    })
  }

  const body = posts
    .map(
      (p) =>
        `    Post {\n` +
        `        slug: ${rustStr(p.slug)},\n` +
        `        title: ${rustStr(p.title)},\n` +
        `        description: ${rustStr(p.description)},\n` +
        `        date: ${rustStr(p.date)},\n` +
        `        authors: &[${p.authors
          .map((a) => `Author { name: ${rustStr(a.name)}, twitter: ${rustStr(a.twitter)} }`)
          .join(', ')}],\n` +
        `    },`
    )
    .join('\n')

  const out =
    `//! Blog post metadata for the Rust feed route.\n` +
    `//!\n` +
    `//! The React route reads this by importing 64 MDX modules at request time.\n` +
    `//! It is static, so it is read once at build time here instead.\n` +
    `//!\n` +
    `//! Do not edit; regenerate with \`pnpm rust:posts\`.\n\n` +
    `pub struct Author {\n    pub name: &'static str,\n    pub twitter: &'static str,\n}\n\n` +
    `pub struct Post {\n` +
    `    pub slug: &'static str,\n` +
    `    pub title: &'static str,\n` +
    `    pub description: &'static str,\n` +
    `    pub date: &'static str,\n` +
    `    pub authors: &'static [Author],\n` +
    `}\n\n` +
    `pub static POSTS: &[Post] = &[\n${body}\n];\n`

  fs.mkdirSync(path.dirname(outRs), { recursive: true })
  fs.writeFileSync(outRs, out)

  for (const s of skipped) console.error(`  skipped ${s}`)
  console.log(`[gen-posts] ${posts.length} post(s) -> ${outRs}`)
}

main()
