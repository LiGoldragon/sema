"""The Sema v0 tree. Only semantic tree data is retained."""
from __future__ import annotations
from dataclasses import dataclass
from enum import Enum
from typing import TypeAlias

@dataclass(frozen=True)
class Words:
    value: str
@dataclass(frozen=True)
class Emphasis:
    text: Text
@dataclass(frozen=True)
class Strong:
    text: Text
@dataclass(frozen=True)
class InlineCode:
    value: str
@dataclass(frozen=True)
class Place:
    titles: tuple[Text, ...] = ()
@dataclass(frozen=True)
class Url:
    value: str
@dataclass(frozen=True)
class Reference:
    text: Text
    target: Place | Url
Run: TypeAlias = Words | Emphasis | Strong | InlineCode | Reference
Text: TypeAlias = tuple[Run, ...]

class Language(Enum):
    ETHOS = 'ethos'
    DATOM = 'datom'
    RUST = 'rust'
    NIX = 'nix'
    SHELL = 'shell'
    INI = 'ini'
    MERMAID = 'mermaid'
    PLAIN = ''
@dataclass(frozen=True)
class Statement:
    text: Text
@dataclass(frozen=True)
class Section:
    title: Text
    blocks: tuple[Block, ...]
@dataclass(frozen=True)
class Code:
    language: Language
    text: str
@dataclass(frozen=True)
class List:
    blocks: tuple[Block, ...]
@dataclass(frozen=True)
class Quote:
    blocks: tuple[Block, ...]
@dataclass(frozen=True)
class Row:
    cells: tuple[Text, ...]
@dataclass(frozen=True)
class Table:
    rows: tuple[Row, ...]
Block: TypeAlias = Statement | Section | Code | List | Quote | Table
@dataclass(frozen=True)
class Outline:
    title: Text
    children: tuple[Outline, ...]
class Kind(Enum):
    HEADINGS = 'headings'
    STATEMENTS = 'statements'
    CODE = 'code'
    REFERENCES = 'references'
@dataclass(frozen=True)
class Insert:
    place: Place
    block: Block
@dataclass(frozen=True)
class Replace:
    place: Place
    old: Block
    new: Block
@dataclass(frozen=True)
class Remove:
    place: Place
    block: Block
Edit: TypeAlias = Insert | Replace | Remove
@dataclass(frozen=True)
class Document:
    blocks: tuple[Block, ...]
    def print(self) -> Markdown:
        from .markdown import print_document
        return Markdown(print_document(self))
    def outline(self, depth: int) -> Outline:
        from .structural import outline
        return outline(self, depth)
    def code(self, place: Place = Place()) -> tuple[Code, ...]:
        from .structural import code
        return code(self, place)
    def references(self, place: Place = Place()) -> tuple[Reference, ...]:
        from .structural import references
        return references(self, place)
    def search(self, kind: Kind, pattern: str) -> tuple[Place, ...]:
        from .structural import search
        return search(self, kind, pattern)
    def edit(self, edit: Edit) -> Document:
        from .structural import edit_document
        return edit_document(self, edit)
@dataclass(frozen=True)
class Markdown:
    value: str
    def compose(self) -> Document:
        from .markdown import compose
        return compose(self.value)
class ErrorKind(Enum):
    UNSUPPORTED = 'unsupported'
    MALFORMED = 'malformed'
    LIMIT = 'limit'
@dataclass(frozen=True)
class Error(Exception):
    kind: ErrorKind
    line: int
    detail: str
    def __str__(self):
        return f'{self.kind.value} at line {self.line}: {self.detail}'
class RefusalKind(Enum):
    MISSING = 'missing'
    AMBIGUOUS = 'ambiguous'
    INVALID = 'invalid'
@dataclass(frozen=True)
class Refusal(Exception):
    kind: RefusalKind
    place: Place
    detail: str
    def __str__(self):
        return f'{self.kind.value}: {self.detail}'
