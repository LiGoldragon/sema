"""Tree queries and immutable, atomic edits; Place names section titles."""
from __future__ import annotations
from dataclasses import replace
from .model import *
from .markdown import text_plain, print_document


def children(block: Block) -> tuple[Block, ...]:
    return block.blocks if isinstance(block, (Section, List, Quote)) else ()


def walk(blocks: tuple[Block, ...], place: Place = Place()):
    for block in blocks:
        here = Place(place.titles + (block.title,)) if isinstance(block, Section) else place
        yield block, here
        yield from walk(children(block), here)


def resolve(document: Document, place: Place) -> tuple[Block, ...]:
    if not place.titles:
        return document.blocks
    matches = [block for block, here in walk(document.blocks)
               if isinstance(block, Section) and here == place]
    if not matches:
        raise Refusal(RefusalKind.MISSING, place, 'section path does not exist')
    if len(matches) > 1:
        raise Refusal(RefusalKind.AMBIGUOUS, place, 'section path names multiple sections')
    return matches[0].blocks


def outline(document: Document, depth: int) -> Outline:
    if type(depth) is not int or depth < 0:
        raise Refusal(RefusalKind.INVALID, Place(), 'depth must be a nonnegative integer')
    def descend(blocks, remaining):
        if not remaining: return ()
        result = []
        for block in blocks:
            if isinstance(block, Section):
                result.append(Outline(block.title, descend(block.blocks, remaining - 1)))
            elif isinstance(block, (List, Quote)):
                result.extend(descend(block.blocks, remaining))
        return tuple(result)
    # Document is a vector and has no title: the synthetic root has empty Text.
    return Outline((), descend(document.blocks, depth))


def code(document: Document, place: Place) -> tuple[Code, ...]:
    return tuple(block for block, _ in walk(resolve(document, place), place) if isinstance(block, Code))


def texts(block: Block):
    if isinstance(block, Section): yield block.title
    elif isinstance(block, Statement): yield block.text
    elif isinstance(block, Table):
        for row in block.rows: yield from row.cells


def text_references(text: Text):
    for run in text:
        if isinstance(run, Reference):
            yield run
            yield from text_references(run.text)
        elif isinstance(run, (Strong, Emphasis)):
            yield from text_references(run.text)


def references(document: Document, place: Place) -> tuple[Reference, ...]:
    result = []
    # The selected section title belongs to the section, so include it too.
    blocks = resolve(document, place)
    if place.titles: result.extend(text_references(place.titles[-1]))
    for block, _ in walk(blocks, place):
        for text in texts(block): result.extend(text_references(text))
    return tuple(result)


def search(document: Document, kind: Kind, pattern: str) -> tuple[Place, ...]:
    if not isinstance(kind, Kind) or not isinstance(pattern, str):
        raise Refusal(RefusalKind.INVALID, Place(), 'search needs Kind and a literal string Pattern')
    result = []
    for block, place in walk(document.blocks):
        candidates = []
        if kind == Kind.HEADINGS and isinstance(block, Section): candidates.append(text_plain(block.title))
        elif kind == Kind.STATEMENTS and isinstance(block, Statement): candidates.append(text_plain(block.text))
        elif kind == Kind.CODE and isinstance(block, Code): candidates.append(block.text)
        elif kind == Kind.REFERENCES:
            for text in texts(block):
                for reference in text_references(text):
                    candidates.append(text_plain(reference.text))
                    candidates.append(reference.target.value if isinstance(reference.target, Url)
                                      else '/'.join(text_plain(x) for x in reference.target.titles))
        if any(pattern in candidate for candidate in candidates) and place not in result:
            result.append(place)
    return tuple(result)


def edit_document(document: Document, edit: Edit) -> Document:
    if not isinstance(edit, (Insert, Replace, Remove)):
        raise Refusal(RefusalKind.INVALID, Place(), 'unknown edit variant')
    selected = resolve(document, edit.place)
    if isinstance(edit, Insert):
        updated = selected + (edit.block,)
    else:
        old = edit.old if isinstance(edit, Replace) else edit.block
        indices = [i for i, block in enumerate(selected) if block == old]
        if not indices:
            raise Refusal(RefusalKind.MISSING, edit.place, 'exact old block is absent from this section')
        if len(indices) > 1:
            raise Refusal(RefusalKind.AMBIGUOUS, edit.place, 'exact old block occurs more than once')
        index = indices[0]
        updated = selected[:index] + ((edit.new,) if isinstance(edit, Replace) else ()) + selected[index + 1:]
    def change(blocks, path):
        if path == edit.place: return updated
        result = []
        for block in blocks:
            if isinstance(block, Section):
                here = Place(path.titles + (block.title,))
                result.append(replace(block, blocks=change(block.blocks, here)))
            elif isinstance(block, (List, Quote)):
                result.append(replace(block, blocks=change_container(block.blocks, path)))
            else: result.append(block)
        return tuple(result)
    def change_container(blocks, path):
        # Containers share their surrounding Place, but are not section owners.
        result = []
        for block in blocks:
            if isinstance(block, Section):
                here = Place(path.titles + (block.title,))
                result.append(replace(block, blocks=change(block.blocks, here)))
            elif isinstance(block, (List, Quote)):
                result.append(replace(block, blocks=change_container(block.blocks, path)))
            else: result.append(block)
        return tuple(result)
    result = Document(change(document.blocks, Place()))
    try:
        print_document(result)
    except (Error, TypeError, ValueError) as error:
        raise Refusal(RefusalKind.INVALID, edit.place, f'edit cannot project to the Markdown profile: {error}') from error
    return result
