"""Read-only fixture probe. Front matter is explicitly outside Document."""
import hashlib
import json
from dataclasses import fields, is_dataclass
from pathlib import Path
import sys
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from sema import Markdown, Error, Statement, Words, InlineCode

ROOT = Path('/git/github.com/LiGoldragon/sema-tests/fixtures')
OUT = Path(__file__).resolve().parents[1] / 'evidence'

def counts(value, result=None):
    result = {} if result is None else result
    if is_dataclass(value):
        name = type(value).__name__
        result[name] = result.get(name, 0) + 1
        for field in fields(value): counts(getattr(value, field.name), result)
    elif isinstance(value, tuple):
        for child in value: counts(child, result)
    return result

def body_projection(source):
    """Fixture-only envelope handling; not a Sema parser capability."""
    lines = source.splitlines(keepends=True)
    if lines and lines[0].strip() == '---':
        end = next(i for i in range(1, len(lines)) if lines[i].strip() == '---')
        return ''.join(lines[end + 1:]).lstrip('\n')
    return source

def main():
    results = []
    for row in (ROOT / 'SOURCES.tsv').read_text().splitlines():
        repo, remote, rev, relative, blob, sha = row.split('\t')
        raw = (ROOT / repo / relative).read_bytes()
        assert hashlib.sha256(raw).hexdigest() == sha
        source = raw.decode()
        try:
            Markdown(source).compose()
        except Error as error:
            strict = {'accepted': False, 'kind': error.kind.value, 'line': error.line, 'detail': error.detail}
        else:
            raise AssertionError('Fixture front matter must be refused')
        body = body_projection(source)
        document = Markdown(body).compose()
        printed = document.print().value
        assert Markdown(printed).compose() == document
        assert all(isinstance(x, Statement) for x in document.blocks)
        assert len(document.blocks) == (3 if repo == 'psyche-belief' else 1)
        shape = counts(document)
        if repo == 'mind-belief': assert shape['InlineCode'] == 5
        else: assert shape['Words'] == 3
        (OUT / f'{repo}.printed.md').write_text(printed)
        results.append({'repository': repo, 'revision': rev, 'path': relative,
                        'sha256_verified': sha, 'strict_full_fixture': strict,
                        'projection': 'body-only; YAML envelope removed by external fixture adapter',
                        'source_bytes': len(raw), 'body_bytes': len(body.encode()), 'printed_bytes': len(printed.encode()),
                        'full_fixture_byte_equal': raw == printed.encode(),
                        'body_byte_equal': body.encode() == printed.encode(),
                        'typed_tree_roundtrip_equal': True, 'shape': shape})
    encoded = json.dumps(results, indent=2) + '\n'
    (OUT / 'fixtures.json').write_text(encoded)
    print(encoded)
if __name__ == '__main__': main()
