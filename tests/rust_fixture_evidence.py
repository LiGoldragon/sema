"""External fixture body adapter and byte evidence for the Rust executable."""
import hashlib
import json
import re
import subprocess
import sys
from pathlib import Path
ROOT = Path('/git/github.com/LiGoldragon/sema-tests/fixtures')
OUT = Path(__file__).resolve().parents[1] / 'evidence'
BIN = sys.argv[1]

def run(mode, data):
    return subprocess.run([BIN, mode], input=data, stdout=subprocess.PIPE, stderr=subprocess.PIPE)

results = []
for row in (ROOT / 'SOURCES.tsv').read_text().splitlines():
    repo, remote, revision, relative, blob, sha = row.split('\t')
    raw = (ROOT / repo / relative).read_bytes()
    assert hashlib.sha256(raw).hexdigest() == sha
    strict = run('print', raw)
    assert strict.returncode == 1
    assert b'Unsupported at line 1' in strict.stderr
    lines = raw.splitlines(keepends=True)
    assert lines[0].strip() == b'---'
    end = next(i for i in range(1, len(lines)) if lines[i].strip() == b'---')
    envelope = b''.join(lines[:end + 1])
    remaining_body = b''.join(lines[end + 1:])
    body = remaining_body.lstrip(b'\n')
    remaining_printed = run('print', remaining_body)
    assert remaining_printed.returncode == 0, remaining_printed.stderr
    printed = run('print', body)
    assert printed.returncode == 0, printed.stderr
    assert remaining_printed.stdout == printed.stdout
    tree = run('tree', body)
    assert tree.returncode == 0
    typed = tree.stdout.decode()
    counts = {name: len(re.findall(r'^\s*' + name + r'\(', typed, re.M)) for name in ['Document', 'Statement', 'Words', 'Code']}
    assert counts == ({'Document': 1, 'Statement': 3, 'Words': 3, 'Code': 0} if repo == 'psyche-belief'
                      else {'Document': 1, 'Statement': 1, 'Words': 6, 'Code': 5}), counts
    # print() itself checks typed tree equality by composing its result.
    assert run('tree', printed.stdout).stdout == tree.stdout
    assert run('print', printed.stdout).stdout == printed.stdout
    (OUT / f'{repo}.rust.printed.md').write_bytes(printed.stdout)
    (OUT / f'{repo}.rust.tree.txt').write_bytes(tree.stdout)
    results.append({'repository':repo,'revision':revision,'path':relative,'sha256_verified':sha,
                    'strict_full_fixture':{'exit':strict.returncode,'error':strict.stderr.decode().strip()},
                    'adapter':'external body-only projection, YAML front matter excluded',
                    'front_matter': b''.join(lines[:end+1]).decode(),
                    'source_bytes':len(raw),'envelope_through_closing_delimiter_bytes':len(envelope),
                    'remaining_body_bytes_including_separator':len(remaining_body),
                    'separator_blank_bytes_explicitly_removed':len(remaining_body)-len(body),
                    'postseparator_body_bytes':len(body),'printed_bytes':len(printed.stdout),
                    'remaining_body_byte_equal':remaining_body==remaining_printed.stdout,
                    'remaining_body_typed_tree_equal':run('tree',remaining_body).stdout==tree.stdout,
                    'full_fixture_byte_equal':raw==printed.stdout,'postseparator_body_byte_equal':body==printed.stdout,
                    'typed_tree_roundtrip_equal':True,'shape':counts})
report = json.dumps({'binary':BIN,'fixtures':results},indent=2)+'\n'
(OUT/'rust-fixtures.json').write_text(report)
print(report)
