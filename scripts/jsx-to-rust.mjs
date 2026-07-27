/**
 * Converts zero-prop, purely-static JSX components into Rust string constants.
 *
 * The homepage's 12 icon components are ~960 lines of React that render exactly
 * the same SVG on every request. As React they cost a node in the tree, a slice
 * of the Flight payload, and client bytes. As `&'static str` in the Rust binary
 * they cost nothing at request time.
 *
 * Deliberately narrow: it accepts only what these files actually contain (pure
 * markup, no props, no expressions) and *throws* on anything else rather than
 * guessing. A converter that silently mistranslates markup is worse than one
 * that refuses to try.
 */

import fs from 'node:fs'
import path from 'node:path'

/** React prop -> HTML/SVG attribute. Anything camelCase and absent from this
 *  table is kebab-cased, which is right for CSS-ish attributes and wrong for
 *  SVG's genuinely camelCase ones — so those are all listed explicitly. */
const ATTR = {
  className: 'class',
  htmlFor: 'for',
  strokeWidth: 'stroke-width',
  strokeLinecap: 'stroke-linecap',
  strokeLinejoin: 'stroke-linejoin',
  strokeDasharray: 'stroke-dasharray',
  strokeDashoffset: 'stroke-dashoffset',
  strokeMiterlimit: 'stroke-miterlimit',
  strokeOpacity: 'stroke-opacity',
  fillRule: 'fill-rule',
  fillOpacity: 'fill-opacity',
  clipRule: 'clip-rule',
  clipPath: 'clip-path',
  stopColor: 'stop-color',
  stopOpacity: 'stop-opacity',
  vectorEffect: 'vector-effect',
  shapeRendering: 'shape-rendering',
  colorInterpolationFilters: 'color-interpolation-filters',
  // SVG attributes that really are camelCase in markup:
  gradientUnits: 'gradientUnits',
  gradientTransform: 'gradientTransform',
  patternUnits: 'patternUnits',
  patternContentUnits: 'patternContentUnits',
  maskUnits: 'maskUnits',
  maskContentUnits: 'maskContentUnits',
  filterUnits: 'filterUnits',
  clipPathUnits: 'clipPathUnits',
  primitiveUnits: 'primitiveUnits',
  markerWidth: 'markerWidth',
  markerHeight: 'markerHeight',
  markerUnits: 'markerUnits',
  refX: 'refX',
  refY: 'refY',
  viewBox: 'viewBox',
  preserveAspectRatio: 'preserveAspectRatio',
  xmlnsXlink: 'xmlns:xlink',
  xlinkHref: 'xlink:href',
  spreadMethod: 'spreadMethod',
  baseFrequency: 'baseFrequency',
  numOctaves: 'numOctaves',
  stdDeviation: 'stdDeviation',
}

const VOID = new Set([
  'area', 'base', 'br', 'col', 'embed', 'hr', 'img', 'input',
  'link', 'meta', 'param', 'source', 'track', 'wbr',
])

class Cursor {
  constructor(src, file) {
    this.s = src
    this.i = 0
    this.file = file
  }
  get rest() {
    return this.s.slice(this.i)
  }
  fail(msg) {
    const line = this.s.slice(0, this.i).split('\n').length
    throw new Error(`${this.file}:${line}: ${msg}`)
  }
  ws() {
    while (this.i < this.s.length && /\s/.test(this.s[this.i])) this.i++
  }
}

function parseNode(c) {
  c.ws()
  if (c.s[c.i] !== '<') c.fail('expected an element')

  if (c.rest.startsWith('<>')) {
    c.i += 2
    let out = ''
    for (;;) {
      c.ws()
      if (c.rest.startsWith('</>')) {
        c.i += 3
        return out
      }
      if (c.i >= c.s.length) c.fail('unterminated fragment')
      out += parseChild(c)
    }
  }

  c.i++
  const name = readName(c)
  const attrs = readAttrs(c)
  const attrText = attrs.length ? ' ' + attrs.join(' ') : ''

  c.ws()
  if (c.rest.startsWith('/>')) {
    c.i += 2
    // Void elements self-close legally; for anything else an explicit closing
    // tag is required or the parser reparents whatever follows.
    return VOID.has(name) ? `<${name}${attrText}>` : `<${name}${attrText}></${name}>`
  }
  if (c.s[c.i] !== '>') c.fail(`expected '>' closing <${name}`)
  c.i++

  let inner = ''
  for (;;) {
    c.ws()
    if (c.rest.startsWith(`</${name}`)) {
      c.i += name.length + 2
      c.ws()
      if (c.s[c.i] !== '>') c.fail(`expected '>' closing </${name}`)
      c.i++
      break
    }
    if (c.i >= c.s.length) c.fail(`unterminated <${name}>`)
    inner += parseChild(c)
  }

  return `<${name}${attrText}>${inner}</${name}>`
}

function parseChild(c) {
  if (c.rest.startsWith('{/*')) {
    const end = c.s.indexOf('*/}', c.i)
    if (end === -1) c.fail('unterminated JSX comment')
    c.i = end + 3
    return ''
  }
  if (c.s[c.i] === '{') {
    c.fail('expression child found; this component is not purely static')
  }
  if (c.s[c.i] === '<') return parseNode(c)

  const next = c.s.slice(c.i).search(/[<{]/)
  const text = next === -1 ? c.rest : c.s.slice(c.i, c.i + next)
  c.i += text.length
  return escapeText(text.replace(/\s+/g, ' '))
}

function readName(c) {
  const m = /^[A-Za-z][A-Za-z0-9:._-]*/.exec(c.rest)
  if (!m) c.fail('expected a tag name')
  c.i += m[0].length
  if (/^[A-Z]/.test(m[0])) c.fail(`<${m[0]}> is a component, not markup`)
  return m[0]
}

function readAttrs(c) {
  const out = []
  for (;;) {
    c.ws()
    if (c.i >= c.s.length) c.fail('unterminated attribute list')
    if (c.s[c.i] === '>' || c.rest.startsWith('/>')) return out
    if (c.s[c.i] === '{') c.fail('spread attributes are not supported')

    const m = /^[A-Za-z][A-Za-z0-9:._-]*/.exec(c.rest)
    if (!m) c.fail(`unexpected ${JSON.stringify(c.s[c.i])} in attributes`)
    c.i += m[0].length
    const name =
      ATTR[m[0]] ?? (/[A-Z]/.test(m[0]) && !m[0].includes('-') ? kebab(m[0]) : m[0])

    c.ws()
    if (c.s[c.i] !== '=') {
      out.push(`${name}=""`)
      continue
    }
    c.i++
    c.ws()

    let value
    if (c.s[c.i] === '"' || c.s[c.i] === "'") {
      const q = c.s[c.i]
      const end = c.s.indexOf(q, c.i + 1)
      if (end === -1) c.fail('unterminated attribute string')
      value = c.s.slice(c.i + 1, end)
      c.i = end + 1
    } else if (c.s[c.i] === '{') {
      const end = matchBrace(c)
      const raw = c.s.slice(c.i + 1, end).trim()
      c.i = end + 1
      if (/^-?\d+(\.\d+)?$/.test(raw)) value = raw
      else if (/^(['"]).*\1$/s.test(raw)) value = raw.slice(1, -1)
      else if (raw === 'true') value = ''
      else if (raw === 'false' || raw === 'null' || raw === 'undefined') continue
      else c.fail(`attribute ${m[0]} is computed (${raw.slice(0, 40)})`)
    } else {
      c.fail(`attribute ${m[0]} has no value`)
    }
    out.push(`${name}="${escapeAttr(value)}"`)
  }
}

function matchBrace(c) {
  let depth = 0
  for (let i = c.i; i < c.s.length; i++) {
    if (c.s[i] === '{') depth++
    else if (c.s[i] === '}') {
      depth--
      if (depth === 0) return i
    }
  }
  c.fail('unterminated brace')
}

const kebab = (s) => s.replace(/[A-Z]/g, (ch) => '-' + ch.toLowerCase())
const escapeText = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')
const escapeAttr = (s) => s.replace(/&/g, '&amp;').replace(/"/g, '&quot;')

function extractComponents(src, file) {
  const out = []
  const re = /export\s+function\s+(_?[A-Za-z0-9_]+)\s*\(\s*\)\s*\{\s*return\s*\(/g
  let m
  while ((m = re.exec(src))) {
    const c = new Cursor(src, file)
    c.i = m.index + m[0].length
    out.push({ name: m[1], html: parseNode(c) })
  }
  return out
}

const SCREAMING = (name) => {
  const ident = name
    .replace(/([a-z0-9])([A-Z])/g, '$1_$2')
    .replace(/-/g, '_')
    .toUpperCase()
  // `_3DTransformsIcon` would otherwise yield an identifier starting with a
  // digit, which Rust rejects.
  return /^[0-9]/.test(ident) ? `_${ident}` : ident
}

function main() {
  const [inputDir, outFile] = process.argv.slice(2)
  if (!inputDir || !outFile) {
    console.error('usage: jsx-to-rust.mjs <dir-of-tsx> <out.rs>')
    process.exit(1)
  }

  const files = fs.readdirSync(inputDir).filter((f) => f.endsWith('.tsx')).sort()
  const consts = []
  let lines = 0
  let skipped = 0

  for (const file of files) {
    const src = fs.readFileSync(path.join(inputDir, file), 'utf8')
    lines += src.split('\n').length
    try {
      for (const { name, html } of extractComponents(src, file)) {
        consts.push({ ident: SCREAMING(name), from: `${file}:${name}`, html })
      }
    } catch (e) {
      console.error(`  skipped ${file}: ${e.message}`)
      skipped++
    }
  }

  const body = consts
    .map((c) => `/// Converted from \`${c.from}\`.\npub const ${c.ident}: &str = r##"${c.html}"##;\n`)
    .join('\n')

  const header =
    `//! Static SVG, converted from React by \`scripts/jsx-to-rust.mjs\`.\n` +
    `//!\n` +
    `//! These components took no props and rendered identical markup on every\n` +
    `//! request. As string constants they cost no React tree, no Flight payload,\n` +
    `//! and no client bytes.\n` +
    `//!\n` +
    `//! Do not edit; regenerate with \`pnpm rust:icons\`.\n\n`

  fs.mkdirSync(path.dirname(outFile), { recursive: true })
  fs.writeFileSync(outFile, header + body)
  console.log(
    `[jsx-to-rust] ${consts.length} component(s) from ${files.length - skipped}/${files.length} ` +
      `file(s) (${lines} lines of TSX) -> ${outFile}`
  )
}

main()
