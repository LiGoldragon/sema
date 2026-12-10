"""One semantic projection, read and printed in opposite directions.

The accepted Markdown profile is explicit: unsupported semantic shapes fail.
Presentation spellings normalize; the tree contains no source or trivia cache.
"""
from __future__ import annotations
import re
from urllib.parse import quote, unquote
from .model import *

MAX_NESTING = 64
HEADING = re.compile(r'^(#{1,6})\s+(.+?)\s*#*\s*$')
FENCE = re.compile(r'^(`{3,}|~{3,})([^\s]*)\s*$')
BULLET = re.compile(r'^[-+*] +(.+)$')
SEPARATOR = re.compile(r'^\s*:?-{3,}:?\s*$')

def fail(detail: str, line: int = 1, kind: ErrorKind = ErrorKind.UNSUPPORTED):
    raise Error(kind, line, detail)

def inline(source: str, line: int = 1, level: int = 0) -> Text:
    if level > MAX_NESTING:
        fail('inline nesting budget exceeded', line, ErrorKind.LIMIT)
    runs: list[Run] = []
    words: list[str] = []
    def flush():
        if words:
            runs.append(Words(''.join(words)))
            words.clear()
    i = 0
    while i < len(source):
        c = source[i]
        if c == '\\' and i + 1 < len(source):
            words.append(source[i + 1]); i += 2; continue
        if source.startswith('![', i):
            fail('images have no v0 Run variant', line)
        if c == '`':
            marker = re.match(r'`+', source[i:])[0]
            end = source.find(marker, i + len(marker))
            if end < 0:
                fail('unclosed inline code', line, ErrorKind.MALFORMED)
            flush()
            value = source[i + len(marker):end].replace('\n', ' ')
            if value.startswith(' ') and value.endswith(' ') and value.strip():
                value = value[1:-1]
            runs.append(InlineCode(value)); i = end + len(marker); continue
        if c == '[':
            # Balanced label: nested emphasis/code is handled by recursive descent.
            depth, j = 1, i + 1
            while j < len(source) and depth:
                if source[j] == '\\': j += 2; continue
                if source[j] == '[': depth += 1
                if source[j] == ']': depth -= 1
                j += 1
            if depth or j >= len(source) or source[j] != '(':
                fail('only inline links are supported; escape literal brackets', line)
            start, depth, k = j + 1, 1, j + 1
            while k < len(source) and depth:
                if source[k] == '\\': k += 2; continue
                if source[k] == '(': depth += 1
                if source[k] == ')': depth -= 1
                k += 1
            if depth: fail('unclosed link target', line, ErrorKind.MALFORMED)
            target = source[start:k - 1]
            if not target or any(x.isspace() for x in target):
                fail('link titles and whitespace targets have no v0 representation', line)
            flush()
            if target.startswith('#sema:'):
                parts = target[len('#sema:'):].split('/') if target[len('#sema:'):] else []
                destination = Place(tuple(inline(unquote(x), line, level + 1) for x in parts))
            else:
                destination = Url(target)
            runs.append(Reference(inline(source[i + 1:j - 1], line, level + 1), destination))
            i = k; continue
        if c in '*_':
            marker = c * (2 if source.startswith(c * 2, i) else 1)
            # Triple delimiters are two nested runs with the same extent.
            triple = source.startswith(c * 3, i)
            if triple: marker = c * 3
            end = source.find(marker, i + len(marker))
            if end < 0: fail('unclosed emphasis; escape literal markers', line, ErrorKind.MALFORMED)
            flush()
            child = inline(source[i + len(marker):end], line, level + 1)
            if triple: runs.append(Strong((Emphasis(child),)))
            else: runs.append(Strong(child) if len(marker) == 2 else Emphasis(child))
            i = end + len(marker); continue
        if c == '<' or (c == '&' and re.match(r'&(?:#\d+|#x[\da-fA-F]+|\w+);', source[i:])):
            fail('HTML, autolinks and entity syntax are outside the v0 profile', line)
        if source.startswith('~~', i): fail('strikethrough has no v0 Run variant', line)
        words.append(c); i += 1
    flush()
    return tuple(runs)

def text_plain(text: Text) -> str:
    return ''.join(run.value if isinstance(run, (Words, InlineCode)) else text_plain(run.text) for run in text)

def escape_words(value: str) -> str:
    return re.sub(r'([\\`*_\[\]<>!|&#~])', r'\\\1', value)

def print_text(text: Text) -> str:
    result = []
    for run in text:
        if isinstance(run, Words): result.append(escape_words(run.value))
        elif isinstance(run, InlineCode):
            width = max([len(x) for x in re.findall(r'`+', run.value)] + [0]) + 1
            marker = '`' * width
            pad = ' ' if run.value.startswith('`') or run.value.endswith('`') or (run.value.strip() and (run.value.startswith(' ') or run.value.endswith(' '))) else ''
            result.append(marker + pad + run.value + pad + marker)
        elif isinstance(run, Emphasis): result.append('*' + print_text(run.text) + '*')
        elif isinstance(run, Strong): result.append('__' + print_text(run.text) + '__')
        elif isinstance(run, Reference):
            target = run.target.value if isinstance(run.target, Url) else '#sema:' + '/'.join(quote(print_text(t), safe='') for t in run.target.titles)
            result.append('[' + print_text(run.text) + '](' + target + ')')
        else: raise TypeError(f'unknown Run {type(run)}')
    return ''.join(result)

def cells(line: str) -> list[str]:
    value = line.strip()
    if value.startswith('|'): value = value[1:]
    if value.endswith('|') and not value.endswith('\\|'): value = value[:-1]
    # Pipes inside code must be escaped as in GFM.
    return [x.strip() for x in re.split(r'(?<!\\)\|', value)]

def compose(source: str) -> Document:
    if '\x00' in source: fail('NUL is not supported', kind=ErrorKind.MALFORMED)
    return Document(parse_blocks(source.splitlines(), 1, 0))

def parse_blocks(lines: list[str], offset: int, level: int) -> tuple[Block, ...]:
    if level > MAX_NESTING: fail('block nesting budget exceeded', offset, ErrorKind.LIMIT)
    flat: list[Block | tuple[int, Text]] = []
    i = 0
    while i < len(lines):
        line, number = lines[i], offset + i
        if not line.strip(): i += 1; continue
        if line.strip() == '---' and i == 0:
            fail('YAML front matter or thematic break has no v0 Block variant', number)
        if re.match(r'^\s{0,3}(?:([-*_])\s*){3,}$', line): fail('thematic break has no v0 Block variant', number)
        h = HEADING.match(line)
        if h:
            flat.append((len(h[1]), inline(h[2], number))); i += 1; continue
        fence = FENCE.match(line)
        if fence:
            try: language = Language(fence[2].lower())
            except ValueError: fail(f'unknown fence language {fence[2]!r}', number)
            marker, payload = fence[1], []
            i += 1
            while i < len(lines) and not re.match(r'^' + re.escape(marker[0]) + '{' + str(len(marker)) + r',}\s*$', lines[i]):
                payload.append(lines[i]); i += 1
            if i == len(lines): fail('unclosed code fence', number, ErrorKind.MALFORMED)
            flat.append(Code(language, '\n'.join(payload))); i += 1; continue
        if line.startswith('>'):
            inner = []
            while i < len(lines) and lines[i].startswith('>'):
                inner.append(re.sub(r'^> ?', '', lines[i])); i += 1
            flat.append(Quote(parse_blocks(inner, number, level + 1))); continue
        if BULLET.match(line):
            items = []
            while i < len(lines) and BULLET.match(lines[i]):
                at = offset + i
                match = BULLET.match(lines[i]); item = [match[1]]
                indent = len(lines[i]) - len(match[1]); i += 1
                while i < len(lines) and lines[i].startswith(' ' * indent):
                    item.append(lines[i][indent:]); i += 1
                parsed = parse_blocks(item, at, level + 1)
                if len(parsed) != 1:
                    fail('a list item with multiple blocks needs an Item type absent from v0', at)
                items.extend(parsed)
            flat.append(List(tuple(items))); continue
        if re.match(r'^\d+[.)] ', line): fail('ordered list numbering is absent from v0 List', number)
        if line.startswith(('    ', '\t')): fail('indented code is outside the fenced-code profile', number)
        if i + 1 < len(lines) and '|' in lines[i] and all(SEPARATOR.match(x) for x in cells(lines[i + 1])):
            header = cells(line)
            separators = cells(lines[i + 1])
            if len(header) != len(separators): fail('table width differs', number, ErrorKind.MALFORMED)
            if any(':' in x for x in separators): fail('table alignment has no v0 position', number + 1)
            rows = [Row(tuple(inline(x, number) for x in header))]; i += 2
            while i < len(lines) and lines[i].strip() and '|' in lines[i]:
                row = cells(lines[i])
                if len(row) != len(header): fail('table width differs', offset + i, ErrorKind.MALFORMED)
                rows.append(Row(tuple(inline(x, offset + i) for x in row))); i += 1
            flat.append(Table(tuple(rows))); continue
        paragraph = [line]; i += 1
        while i < len(lines) and lines[i].strip():
            next_line = lines[i]
            if HEADING.match(next_line) or FENCE.match(next_line) or BULLET.match(next_line) or next_line.startswith('>'):
                break
            if re.match(r'^\s*(?:=+|-+)\s*$', next_line): fail('Setext headings are outside the ATX profile', offset + i)
            paragraph.append(next_line); i += 1
        if any(x.endswith(('  ', '\\')) for x in paragraph): fail('hard line breaks have no v0 Run variant', number)
        flat.append(Statement(inline(' '.join(paragraph), number)))
    # Headings determine containment; printed depth is the tree depth.
    def nest(index: int, parent_depth: int) -> tuple[list[Block], int]:
        result = []
        while index < len(flat):
            entry = flat[index]
            if isinstance(entry, tuple):
                depth, title = entry
                if depth <= parent_depth: break
                children, index = nest(index + 1, depth)
                result.append(Section(title, tuple(children)))
            else:
                result.append(entry); index += 1
        return result, index
    return tuple(nest(0, 0)[0])

def print_blocks(blocks: tuple[Block, ...], depth: int = 0) -> str:
    result = []
    for block in blocks:
        if isinstance(block, Statement):
            content = print_text(block.text)
            # Protect paragraph starts that Markdown otherwise reads structurally.
            content = re.sub(r'^(#{1,6})(?=\s)', r'\\\1', content)
            content = re.sub(r'^([-+])(?=\s)', r'\\\1', content)
            content = re.sub(r'^(\d+)([.)])(?=\s)', r'\1\\\2', content)
            result.append(content)
        elif isinstance(block, Section):
            if depth >= 6: fail('Markdown has only six heading levels', kind=ErrorKind.LIMIT)
            title = print_text(block.title)
            content = '#' * (depth + 1) + ' ' + title
            children = print_blocks(block.blocks, depth + 1)
            result.append(content + ('\n\n' + children if children else ''))
        elif isinstance(block, Code):
            width = max([len(x) for x in re.findall(r'(?m)^`+', block.text)] + [2]) + 1
            fence = '`' * width
            result.append(fence + block.language.value + '\n' + block.text + ('\n' if block.text else '') + fence)
        elif isinstance(block, Quote):
            result.append('\n'.join('> ' + x if x else '>' for x in print_blocks(block.blocks, depth).split('\n')))
        elif isinstance(block, List):
            items = []
            for item in block.blocks:
                rendered = print_blocks((item,), depth).split('\n')
                items.append('- ' + rendered[0] + ''.join('\n  ' + x for x in rendered[1:]))
            result.append('\n'.join(items))
        elif isinstance(block, Table):
            if not block.rows or not block.rows[0].cells: fail('Markdown tables need a header and cells', kind=ErrorKind.MALFORMED)
            width = len(block.rows[0].cells)
            if any(len(r.cells) != width for r in block.rows): fail('table width differs', kind=ErrorKind.MALFORMED)
            rows = ['| ' + ' | '.join(print_text(t) for t in r.cells) + ' |' for r in block.rows]
            rows.insert(1, '| ' + ' | '.join('---' for _ in range(width)) + ' |')
            result.append('\n'.join(rows))
        else: raise TypeError(f'unknown Block {type(block)}')
    return '\n\n'.join(result)

def print_document(document: Document) -> str:
    result = print_blocks(document.blocks)
    printed = result + ('\n' if result else '')
    if compose(printed) != document:
        fail('tree is not representable in the canonical Markdown profile', kind=ErrorKind.UNSUPPORTED)
    return printed
