//! Sema v0: a typed semantic Markdown tree, with no stored source/trivia.
use std::fmt;

pub type Text = Vec<Run>;
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Run {
    Words(String),
    Emphasis(Text),
    Strong(Text),
    Code(String),
    Reference(Reference),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reference {
    pub text: Text,
    pub target: Target,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    Place(Place),
    Url(String),
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Place(pub Vec<Text>);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Title(pub Text);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Section {
    pub title: Title,
    pub blocks: Vec<Block>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Code {
    pub language: Language,
    pub text: Text,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Language {
    Ethos,
    Datom,
    Rust,
    Nix,
    Shell,
    Ini,
    Mermaid,
    Plain,
}
impl Language {
    fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "ethos" => Self::Ethos,
            "datom" => Self::Datom,
            "rust" => Self::Rust,
            "nix" => Self::Nix,
            "shell" => Self::Shell,
            "ini" => Self::Ini,
            "mermaid" => Self::Mermaid,
            "" => Self::Plain,
            _ => return None,
        })
    }
    fn name(&self) -> &'static str {
        match self {
            Self::Ethos => "ethos",
            Self::Datom => "datom",
            Self::Rust => "rust",
            Self::Nix => "nix",
            Self::Shell => "shell",
            Self::Ini => "ini",
            Self::Mermaid => "mermaid",
            Self::Plain => "",
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row(pub Vec<Text>);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Block {
    Statement(Text),
    Section(Section),
    Code(Code),
    List(Vec<Block>),
    Quote(Vec<Block>),
    Table(Vec<Row>),
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Document(pub Vec<Block>);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Markdown(pub String);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outline {
    pub title: Title,
    pub children: Vec<Outline>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Depth(pub i64);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pattern(pub String);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    Headings,
    Statements,
    Code,
    References,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Edit {
    Insert {
        place: Place,
        block: Block,
    },
    Replace {
        place: Place,
        old: Block,
        new: Block,
    },
    Remove {
        place: Place,
        block: Block,
    },
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ErrorKind {
    Unsupported,
    Malformed,
    Limit,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    pub kind: ErrorKind,
    pub line: usize,
    pub detail: String,
}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?} at line {}: {}", self.kind, self.line, self.detail)
    }
}
impl std::error::Error for Error {}
fn unsupported(line: usize, detail: impl Into<String>) -> Error {
    Error {
        kind: ErrorKind::Unsupported,
        line,
        detail: detail.into(),
    }
}
fn malformed(line: usize, detail: impl Into<String>) -> Error {
    Error {
        kind: ErrorKind::Malformed,
        line,
        detail: detail.into(),
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RefusalKind {
    Missing,
    Ambiguous,
    Invalid,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub kind: RefusalKind,
    pub place: Place,
    pub detail: String,
}
fn refusal(kind: RefusalKind, place: &Place, detail: &str) -> Refusal {
    Refusal {
        kind,
        place: place.clone(),
        detail: detail.into(),
    }
}
pub trait Composable {
    fn compose(&self) -> Result<Document, Error>;
}
pub trait Printable {
    fn print(&self) -> Result<Markdown, Error>;
}
pub trait Structural {
    fn outline(&self, depth: Depth) -> Outline;
    fn code(&self, place: &Place) -> Vec<Code>;
    fn references(&self, place: &Place) -> Vec<Reference>;
    fn search(&self, kind: Kind, pattern: &Pattern) -> Vec<Place>;
    fn edit(&mut self, edit: Edit) -> Result<Document, Refusal>;
}

fn flush(runs: &mut Text, words: &mut String) {
    if !words.is_empty() {
        runs.push(Run::Words(std::mem::take(words)));
    }
}
fn delimiter_flanks(
    s: &str,
    start: usize,
    width: usize,
    marker: char,
    line: usize,
) -> Result<(bool, bool), Error> {
    let before = s[..start].chars().next_back();
    let after = s[start + width..].chars().next();
    for neighbor in [before, after].into_iter().flatten() {
        if !neighbor.is_ascii() && !neighbor.is_alphanumeric() && !neighbor.is_whitespace() {
            return Err(unsupported(
                line,
                "non-ASCII punctuation beside emphasis is outside the flanking profile",
            ));
        }
    }
    let before_space = before.is_none_or(char::is_whitespace);
    let after_space = after.is_none_or(char::is_whitespace);
    let before_punctuation = before.is_some_and(|c| c.is_ascii_punctuation());
    let after_punctuation = after.is_some_and(|c| c.is_ascii_punctuation());
    let left = !after_space && (!after_punctuation || before_space || before_punctuation);
    let right = !before_space && (!before_punctuation || after_space || after_punctuation);
    Ok(if marker == '_' {
        (
            left && (!right || before_punctuation),
            right && (!left || after_punctuation),
        )
    } else {
        (left, right)
    })
}
fn inline(s: &str, line: usize, depth: usize) -> Result<Text, Error> {
    if depth > 64 {
        return Err(Error {
            kind: ErrorKind::Limit,
            line,
            detail: "inline nesting exceeds 64".into(),
        });
    }
    let mut runs = vec![];
    let mut words = String::new();
    let mut i = 0;
    while i < s.len() {
        let tail = &s[i..];
        let c = tail.chars().next().unwrap();
        if c == '\\' {
            if let Some(next) = tail[1..].chars().next().filter(char::is_ascii_punctuation) {
                words.push(next);
                i += 1 + next.len_utf8();
            } else {
                words.push('\\');
                i += 1;
            }
            continue;
        }
        if tail.starts_with("![") {
            return Err(unsupported(line, "images have no Run variant"));
        }
        if c == '`' {
            let n = tail.bytes().take_while(|b| *b == b'`').count();
            let mut cursor = n;
            let mut closing = None;
            while cursor < tail.len() {
                let Some(relative) = tail[cursor..].find('`') else {
                    break;
                };
                cursor += relative;
                let run = tail[cursor..].bytes().take_while(|b| *b == b'`').count();
                if run == n {
                    closing = Some(cursor);
                    break;
                }
                cursor += run;
            }
            let end = closing.ok_or_else(|| malformed(line, "unclosed code span"))?;
            let mut value = tail[n..end].replace('\n', " ");
            if value.starts_with(' ') && value.ends_with(' ') && !value.trim().is_empty() {
                value = value[1..value.len() - 1].into();
            }
            flush(&mut runs, &mut words);
            runs.push(Run::Code(value));
            i += end + n;
            continue;
        }
        if c == '[' {
            let close = tail.find("](").ok_or_else(|| {
                unsupported(
                    line,
                    "only inline links are supported; escape literal brackets",
                )
            })?;
            let start = close + 2;
            let mut nesting = 1;
            let mut end = None;
            for (j, ch) in tail[start..].char_indices() {
                if ch == '(' {
                    nesting += 1
                }
                if ch == ')' {
                    nesting -= 1
                }
                if nesting == 0 {
                    end = Some(start + j);
                    break;
                }
            }
            let end = end.ok_or_else(|| malformed(line, "unclosed link"))?;
            let target = &tail[start..end];
            if target.is_empty() || target.chars().any(char::is_whitespace) {
                return Err(unsupported(
                    line,
                    "link titles/whitespace targets have no position",
                ));
            }
            let target = Target::Url(target.into());
            flush(&mut runs, &mut words);
            runs.push(Run::Reference(Reference {
                text: inline(&tail[1..close], line, depth + 1)?,
                target,
            }));
            i += end + 1;
            continue;
        }
        if c == '*' || c == '_' {
            let n = tail.bytes().take_while(|b| *b == c as u8).count();
            if n > 3 {
                return Err(unsupported(
                    line,
                    "emphasis runs longer than three are outside the profile",
                ));
            }
            if !delimiter_flanks(s, i, n, c, line)?.0 {
                words.push_str(&tail[..n]);
                i += n;
                continue;
            }
            let mut cursor = n;
            let mut closing = None;
            while cursor < tail.len() {
                let Some(relative) = tail[cursor..].find(c) else {
                    break;
                };
                cursor += relative;
                let width = tail[cursor..].bytes().take_while(|b| *b == c as u8).count();
                let escaped = tail[..cursor]
                    .bytes()
                    .rev()
                    .take_while(|b| *b == b'\\')
                    .count()
                    % 2
                    == 1;
                if width == n && !escaped {
                    let (opens, closes) = delimiter_flanks(s, i + cursor, width, c, line)?;
                    if opens && !closes {
                        return Err(unsupported(
                            line,
                            "nested same-marker emphasis is outside the bounded profile",
                        ));
                    }
                    if closes {
                        closing = Some(cursor);
                        break;
                    }
                }
                cursor += width;
            }
            let Some(end) = closing else {
                words.push_str(&tail[..n]);
                i += n;
                continue;
            };
            let inner = inline(&tail[n..end], line, depth + 1)?;
            flush(&mut runs, &mut words);
            runs.push(match n {
                1 => Run::Emphasis(inner),
                2 => Run::Strong(inner),
                _ => Run::Strong(vec![Run::Emphasis(inner)]),
            });
            i += end + n;
            continue;
        }
        if c == '<'
            || tail.starts_with("~~")
            || (c == '&'
                && tail.find(';').is_some_and(|n| {
                    tail[1..n]
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '#')
                }))
        {
            return Err(unsupported(
                line,
                "HTML, entities, autolinks and strikethrough are outside profile",
            ));
        }
        words.push(c);
        i += c.len_utf8();
    }
    flush(&mut runs, &mut words);
    Ok(runs)
}
pub fn plain(text: &Text) -> String {
    let mut stack: Vec<&Run> = text.iter().rev().collect();
    let mut result = String::new();
    while let Some(run) = stack.pop() {
        match run {
            Run::Words(s) | Run::Code(s) => result.push_str(s),
            Run::Emphasis(t) | Run::Strong(t) => stack.extend(t.iter().rev()),
            Run::Reference(r) => stack.extend(r.text.iter().rev()),
        }
    }
    result
}
// Iterative cloning lets infallible structural queries handle public deep Text values.
fn clone_text(text: &Text) -> Text {
    enum Task<'a> {
        Text(&'a Text),
        Run(&'a Run),
        Target(&'a Target),
        FinishText(usize),
        Emphasis,
        Strong,
        Reference,
        Place(usize),
    }
    enum Value {
        Text(Text),
        Run(Run),
        Target(Target),
    }
    let mut tasks = vec![Task::Text(text)];
    let mut values = vec![];
    while let Some(task) = tasks.pop() {
        match task {
            Task::Text(t) => {
                tasks.push(Task::FinishText(t.len()));
                tasks.extend(t.iter().rev().map(Task::Run));
            }
            Task::Run(r) => match r {
                Run::Words(s) => values.push(Value::Run(Run::Words(s.clone()))),
                Run::Code(s) => values.push(Value::Run(Run::Code(s.clone()))),
                Run::Emphasis(t) => {
                    tasks.push(Task::Emphasis);
                    tasks.push(Task::Text(t));
                }
                Run::Strong(t) => {
                    tasks.push(Task::Strong);
                    tasks.push(Task::Text(t));
                }
                Run::Reference(r) => {
                    tasks.push(Task::Reference);
                    tasks.push(Task::Target(&r.target));
                    tasks.push(Task::Text(&r.text));
                }
            },
            Task::Target(t) => match t {
                Target::Url(s) => values.push(Value::Target(Target::Url(s.clone()))),
                Target::Place(p) => {
                    tasks.push(Task::Place(p.0.len()));
                    tasks.extend(p.0.iter().rev().map(Task::Text));
                }
            },
            Task::FinishText(n) => {
                let start = values.len() - n;
                let text = values
                    .drain(start..)
                    .map(|v| match v {
                        Value::Run(r) => r,
                        _ => unreachable!(),
                    })
                    .collect();
                values.push(Value::Text(text));
            }
            Task::Emphasis | Task::Strong => {
                let Value::Text(text) = values.pop().unwrap() else {
                    unreachable!()
                };
                values.push(Value::Run(if matches!(task, Task::Emphasis) {
                    Run::Emphasis(text)
                } else {
                    Run::Strong(text)
                }));
            }
            Task::Reference => {
                let Value::Target(target) = values.pop().unwrap() else {
                    unreachable!()
                };
                let Value::Text(text) = values.pop().unwrap() else {
                    unreachable!()
                };
                values.push(Value::Run(Run::Reference(Reference { text, target })));
            }
            Task::Place(n) => {
                let start = values.len() - n;
                let titles = values
                    .drain(start..)
                    .map(|v| match v {
                        Value::Text(t) => t,
                        _ => unreachable!(),
                    })
                    .collect();
                values.push(Value::Target(Target::Place(Place(titles))));
            }
        }
    }
    match values.pop().unwrap() {
        Value::Text(t) => t,
        _ => unreachable!(),
    }
}
fn clone_place(place: &Place) -> Place {
    Place(place.0.iter().map(clone_text).collect())
}
fn check_text(text: &Text) -> Result<(), Error> {
    let mut stack = vec![(text, 0)];
    while let Some((text, depth)) = stack.pop() {
        if depth > 64 {
            return Err(Error {
                kind: ErrorKind::Limit,
                line: 0,
                detail: "tree text nesting exceeds 64".into(),
            });
        }
        for run in text {
            match run {
                Run::Emphasis(t) | Run::Strong(t) => stack.push((t, depth + 1)),
                Run::Reference(r) => {
                    stack.push((&r.text, depth + 1));
                    if let Target::Place(p) = &r.target {
                        stack.extend(p.0.iter().map(|t| (t, depth + 1)));
                    }
                }
                _ => (),
            }
        }
    }
    Ok(())
}
fn check_blocks(blocks: &[Block]) -> Result<(), Error> {
    let mut stack: Vec<(&Block, usize)> = blocks.iter().map(|b| (b, 0)).collect();
    while let Some((block, depth)) = stack.pop() {
        if depth > 64 {
            return Err(Error {
                kind: ErrorKind::Limit,
                line: 0,
                detail: "tree block nesting exceeds 64".into(),
            });
        }
        match block {
            Block::Statement(t) => check_text(t)?,
            Block::Code(c) => check_text(&c.text)?,
            Block::Section(s) => check_text(&s.title.0)?,
            Block::Table(rows) => {
                for row in rows {
                    for t in &row.0 {
                        check_text(t)?;
                    }
                }
            }
            _ => (),
        }
        stack.extend(children(block).iter().map(|b| (b, depth + 1)));
    }
    Ok(())
}
fn escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        if "\\`*_[]<>!|&#~".contains(c) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}
fn text_print(text: &Text) -> Result<String, Error> {
    let mut result = String::new();
    for run in text {
        result.push_str(&match run {
            Run::Words(s) => escape(s),
            Run::Emphasis(t) => format!("*{}*", text_print(t)?),
            Run::Strong(t) => format!("**{}**", text_print(t)?),
            Run::Code(s) => {
                let width = s.split(|c| c != '`').map(str::len).max().unwrap_or(0) + 1;
                let mark = "`".repeat(width);
                let pad = if s.starts_with('`')
                    || s.ends_with('`')
                    || (!s.trim().is_empty() && (s.starts_with(' ') || s.ends_with(' ')))
                {
                    " "
                } else {
                    ""
                };
                format!("{mark}{pad}{s}{pad}{mark}")
            }
            Run::Reference(r) => {
                let target = match &r.target {
                    Target::Url(s) => s,
                    Target::Place(_) => {
                        return Err(unsupported(
                            0,
                            "typed Place has no approved Markdown projection",
                        ))
                    }
                };
                format!("[{}]({target})", text_print(&r.text)?)
            }
        });
    }
    Ok(result)
}
fn heading(s: &str) -> Option<(usize, &str)> {
    let n = s.bytes().take_while(|b| *b == b'#').count();
    if n == 0 || n > 6 || !s.get(n..)?.starts_with([' ', '\t']) {
        return None;
    }
    let mut title = s[n..].trim();
    let trailing = title.bytes().rev().take_while(|b| *b == b'#').count();
    if trailing > 0 && title[..title.len() - trailing].ends_with([' ', '\t']) {
        title = title[..title.len() - trailing].trim_end();
    }
    Some((n, title))
}
fn fence(s: &str) -> Option<(char, usize, &str)> {
    let c = s.chars().next()?;
    if c != '`' && c != '~' {
        return None;
    }
    let n = s.chars().take_while(|x| *x == c).count();
    if n < 3 {
        return None;
    }
    if c == '`' && s[n..].contains('`') {
        return None;
    }
    Some((c, n, s[n..].trim()))
}
fn bullet(s: &str) -> Option<&str> {
    if s.starts_with("- ") || s.starts_with("+ ") || s.starts_with("* ") {
        Some(s[2..].trim_start())
    } else {
        None
    }
}
fn ordered(s: &str) -> bool {
    let n = s.bytes().take_while(u8::is_ascii_digit).count();
    n > 0 && (s[n..].starts_with(". ") || s[n..].starts_with(") "))
}
fn thematic(s: &str) -> bool {
    let t = s.replace(' ', "");
    t.len() >= 3
        && [b'-', b'*', b'_']
            .iter()
            .any(|m| t.bytes().all(|c| c == *m))
}
fn cells(s: &str) -> Vec<String> {
    let s = s.trim();
    let mut result = vec![];
    let mut value = String::new();
    let mut escaped = false;
    let mut last_was_separator = false;
    for c in s.chars() {
        last_was_separator = c == '|' && !escaped;
        if last_was_separator {
            result.push(value.trim().into());
            value.clear();
        } else {
            value.push(c);
        }
        escaped = c == '\\' && !escaped;
    }
    result.push(value.trim().into());
    if s.starts_with('|') {
        result.remove(0);
    }
    if last_was_separator {
        result.pop();
    }
    result
}
fn container_boundary(lines: &[&str], index: usize, offset: usize) -> Result<(), Error> {
    if let Some(next) = lines.get(index) {
        if !next.trim().is_empty()
            && heading(next).is_none()
            && fence(next).is_none()
            && bullet(next).is_none()
            && !ordered(next)
            && !thematic(next)
            && !next.starts_with('>')
        {
            return Err(unsupported(
                offset + index,
                "lazy container continuation is outside the explicit-marker profile",
            ));
        }
    }
    Ok(())
}
fn separator(s: &str) -> bool {
    let t = s.trim().trim_matches(':');
    t.len() >= 3 && t.bytes().all(|c| c == b'-')
}
enum Entry {
    Heading(usize, Text),
    Block(Block),
}
fn parse_blocks(lines: &[&str], offset: usize, depth: usize) -> Result<Vec<Block>, Error> {
    if depth > 64 {
        return Err(Error {
            kind: ErrorKind::Limit,
            line: offset,
            detail: "block nesting exceeds 64".into(),
        });
    }
    let mut entries = vec![];
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        let number = offset + i;
        if line.trim().is_empty() {
            i += 1;
            continue;
        }
        if thematic(line) {
            return Err(unsupported(
                number,
                "YAML front matter/thematic break has no Block variant",
            ));
        }
        if let Some((n, title)) = heading(line) {
            entries.push(Entry::Heading(n, inline(title, number, 0)?));
            i += 1;
            continue;
        }
        if let Some((mark, n, lang)) = fence(line) {
            let language = Language::parse(lang)
                .ok_or_else(|| unsupported(number, format!("unknown fence language {lang:?}")))?;
            let start = i + 1;
            i += 1;
            while i < lines.len() {
                if let Some((m, k, rest)) = fence(lines[i]) {
                    if m == mark && k >= n && rest.is_empty() {
                        break;
                    }
                }
                i += 1;
            }
            if i == lines.len() {
                return Err(malformed(number, "unclosed fence"));
            }
            let raw = lines[start..i].join("\n");
            entries.push(Entry::Block(Block::Code(Code {
                language,
                text: if raw.is_empty() {
                    vec![]
                } else {
                    vec![Run::Words(raw)]
                },
            })));
            i += 1;
            continue;
        }
        if line.starts_with('>') {
            let mut inner = vec![];
            while i < lines.len() && lines[i].starts_with('>') {
                inner.push(lines[i][1..].strip_prefix(' ').unwrap_or(&lines[i][1..]));
                i += 1;
            }
            container_boundary(lines, i, offset)?;
            entries.push(Entry::Block(Block::Quote(parse_blocks(
                &inner,
                number,
                depth + 1,
            )?)));
            continue;
        }
        if bullet(line).is_some() {
            let mut items = vec![];
            while i < lines.len() {
                let Some(first) = bullet(lines[i]) else {
                    break;
                };
                let at = offset + i;
                let indent = lines[i].len() - first.len();
                let mut inner = vec![first];
                i += 1;
                while i < lines.len() && lines[i].starts_with(&" ".repeat(indent)) {
                    inner.push(&lines[i][indent..]);
                    i += 1;
                }
                let parsed = parse_blocks(&inner, at, depth + 1)?;
                if parsed.len() != 1 {
                    return Err(unsupported(
                        at,
                        "multi-block list item needs an Item type absent from v0",
                    ));
                }
                items.extend(parsed);
            }
            container_boundary(lines, i, offset)?;
            entries.push(Entry::Block(Block::List(items)));
            continue;
        }
        if ordered(line) {
            return Err(unsupported(
                number,
                "ordered numbering has no List position",
            ));
        }
        if line.starts_with("    ") || line.starts_with('\t') {
            return Err(unsupported(
                number,
                "indented code outside fenced-code profile",
            ));
        }
        if i + 1 < lines.len()
            && line.contains('|')
            && cells(lines[i + 1]).iter().all(|s| separator(s))
        {
            let head = cells(line);
            let sep = cells(lines[i + 1]);
            if head.len() != sep.len() {
                return Err(malformed(number, "table width differs"));
            }
            if sep.iter().any(|s| s.contains(':')) {
                return Err(unsupported(number + 1, "table alignment has no position"));
            }
            let mut rows = vec![Row(head
                .iter()
                .map(|s| inline(s, number, 0))
                .collect::<Result<_, _>>()?)];
            i += 2;
            while i < lines.len() && !lines[i].trim().is_empty() && lines[i].contains('|') {
                let row = cells(lines[i]);
                if row.len() != head.len() {
                    return Err(malformed(offset + i, "table width differs"));
                }
                rows.push(Row(row
                    .iter()
                    .map(|s| inline(s, offset + i, 0))
                    .collect::<Result<_, _>>()?));
                i += 1;
            }
            entries.push(Entry::Block(Block::Table(rows)));
            continue;
        }
        let mut paragraph = vec![line];
        i += 1;
        while i < lines.len() && !lines[i].trim().is_empty() {
            let next = lines[i];
            if heading(next).is_some()
                || fence(next).is_some()
                || bullet(next).is_some()
                || next.starts_with('>')
                || ordered(next)
                || thematic(next)
            {
                break;
            }
            if next.bytes().all(|b| b == b'=') {
                return Err(unsupported(
                    offset + i,
                    "Setext heading outside ATX profile",
                ));
            }
            paragraph.push(next);
            i += 1;
        }
        if paragraph
            .iter()
            .any(|s| s.ends_with("  ") || s.ends_with('\\'))
        {
            return Err(unsupported(number, "hard line break has no Run variant"));
        }
        entries.push(Entry::Block(Block::Statement(inline(
            &paragraph.join(" "),
            number,
            0,
        )?)));
    }
    fn nest(entries: &[Entry], index: &mut usize, parent: usize) -> Vec<Block> {
        let mut out = vec![];
        while *index < entries.len() {
            match &entries[*index] {
                Entry::Heading(n, t) => {
                    if *n <= parent {
                        break;
                    }
                    *index += 1;
                    let blocks = nest(entries, index, *n);
                    out.push(Block::Section(Section {
                        title: Title(t.clone()),
                        blocks,
                    }));
                }
                Entry::Block(b) => {
                    out.push(b.clone());
                    *index += 1;
                }
            }
        }
        out
    }
    Ok(nest(&entries, &mut 0, 0))
}
impl Composable for Markdown {
    fn compose(&self) -> Result<Document, Error> {
        if self.0.contains('\0') {
            return Err(malformed(1, "NUL unsupported"));
        }
        Ok(Document(parse_blocks(
            &self.0.lines().collect::<Vec<_>>(),
            1,
            0,
        )?))
    }
}
fn print_blocks(blocks: &[Block], depth: usize) -> Result<String, Error> {
    let mut out = vec![];
    for block in blocks {
        out.push(match block {
            Block::Statement(t) => {
                let mut s = text_print(t)?;
                if heading(&s).is_some() || bullet(&s).is_some() {
                    s.insert(0, '\\');
                }
                if ordered(&s) {
                    let n = s.bytes().take_while(u8::is_ascii_digit).count();
                    s.insert(n, '\\');
                }
                s
            }
            Block::Section(s) => {
                if depth >= 6 {
                    return Err(unsupported(0, "Markdown has only six heading levels"));
                }
                let body = print_blocks(&s.blocks, depth + 1)?;
                format!(
                    "{} {}{}{}",
                    "#".repeat(depth + 1),
                    text_print(&s.title.0)?,
                    if body.is_empty() { "" } else { "\n\n" },
                    body
                )
            }
            Block::Code(c) => {
                let raw = plain(&c.text);
                let width = raw
                    .lines()
                    .map(|l| l.bytes().take_while(|b| *b == b'`').count())
                    .max()
                    .unwrap_or(0)
                    .max(2)
                    + 1;
                let f = "`".repeat(width);
                format!(
                    "{f}{}\n{}{}{f}",
                    c.language.name(),
                    raw,
                    if raw.is_empty() { "" } else { "\n" }
                )
            }
            Block::List(items) => {
                let mut result = vec![];
                for item in items {
                    let s = print_blocks(std::slice::from_ref(item), depth)?;
                    result.push(format!("- {}", s.replace('\n', "\n  ")));
                }
                result.join("\n")
            }
            Block::Quote(items) => print_blocks(items, depth)?
                .split('\n')
                .map(|s| {
                    if s.is_empty() {
                        ">".into()
                    } else {
                        format!("> {s}")
                    }
                })
                .collect::<Vec<_>>()
                .join("\n"),
            Block::Table(rows) => {
                if rows.is_empty() || rows[0].0.is_empty() {
                    return Err(malformed(0, "table needs header/cells"));
                }
                let width = rows[0].0.len();
                if rows.iter().any(|r| r.0.len() != width) {
                    return Err(malformed(0, "table width differs"));
                }
                let mut result = vec![];
                for row in rows {
                    let cells = row
                        .0
                        .iter()
                        .map(text_print)
                        .collect::<Result<Vec<_>, _>>()?;
                    result.push(format!("| {} |", cells.join(" | ")));
                }
                result.insert(1, format!("| {} |", vec!["---"; width].join(" | ")));
                result.join("\n")
            }
        });
    }
    Ok(out.join("\n\n"))
}
impl Printable for Document {
    fn print(&self) -> Result<Markdown, Error> {
        check_blocks(&self.0)?;
        let mut text = print_blocks(&self.0, 0)?;
        if !text.is_empty() {
            text.push('\n');
        }
        let result = Markdown(text);
        if result.compose()? != *self {
            return Err(unsupported(
                0,
                "tree is not representable in canonical Markdown profile",
            ));
        }
        Ok(result)
    }
}

fn children(block: &Block) -> &[Block] {
    match block {
        Block::Section(s) => &s.blocks,
        Block::List(v) | Block::Quote(v) => v,
        _ => &[],
    }
}
fn walk<'a>(blocks: &'a [Block], place: &Place, out: &mut Vec<(&'a Block, Place)>) {
    let mut stack: Vec<(&Block, Place)> = blocks
        .iter()
        .rev()
        .map(|b| (b, clone_place(place)))
        .collect();
    while let Some((block, mut here)) = stack.pop() {
        if let Block::Section(s) = block {
            here.0.push(clone_text(&s.title.0));
        }
        stack.extend(
            children(block)
                .iter()
                .rev()
                .map(|b| (b, clone_place(&here))),
        );
        out.push((block, here));
    }
}
fn resolve<'a>(doc: &'a Document, place: &Place) -> Result<&'a [Block], Refusal> {
    for title in &place.0 {
        check_text(title)
            .map_err(|e| refusal(RefusalKind::Invalid, &Place::default(), &e.to_string()))?;
    }
    check_blocks(&doc.0).map_err(|e| refusal(RefusalKind::Invalid, place, &e.to_string()))?;
    if place.0.is_empty() {
        return Ok(&doc.0);
    }
    let mut all = vec![];
    walk(&doc.0, &Place::default(), &mut all);
    let matches = all
        .iter()
        .filter(|(b, p)| matches!(b, Block::Section(_)) && p == place)
        .collect::<Vec<_>>();
    match matches.as_slice() {
        [] => Err(refusal(RefusalKind::Missing, place, "section path absent")),
        [one] => Ok(children(one.0)),
        _ => Err(refusal(
            RefusalKind::Ambiguous,
            place,
            "section path names multiple sections",
        )),
    }
}
fn refs<'a>(text: &'a Text, out: &mut Vec<&'a Reference>) {
    let mut stack: Vec<&Run> = text.iter().rev().collect();
    while let Some(run) = stack.pop() {
        match run {
            Run::Reference(r) => {
                out.push(r);
                stack.extend(r.text.iter().rev());
            }
            Run::Strong(t) | Run::Emphasis(t) => stack.extend(t.iter().rev()),
            _ => (),
        }
    }
}
fn block_refs(block: &Block) -> Vec<&Reference> {
    let mut out = vec![];
    match block {
        Block::Statement(t) => refs(t, &mut out),
        Block::Code(c) => refs(&c.text, &mut out),
        Block::Section(s) => refs(&s.title.0, &mut out),
        Block::Table(rows) => {
            for r in rows {
                for t in &r.0 {
                    refs(t, &mut out)
                }
            }
        }
        _ => (),
    }
    out
}
impl Structural for Document {
    fn outline(&self, depth: Depth) -> Outline {
        let mut result = Outline {
            title: Title(vec![]),
            children: vec![],
        };
        let mut stack: Vec<(&Block, Vec<usize>)> =
            self.0.iter().rev().map(|b| (b, vec![])).collect();
        while let Some((block, path)) = stack.pop() {
            match block {
                Block::Section(section)
                    if depth.0 > 0 && (path.len() as u128) < depth.0 as u128 =>
                {
                    let mut parent = &mut result;
                    for index in &path {
                        parent = &mut parent.children[*index];
                    }
                    let index = parent.children.len();
                    parent.children.push(Outline {
                        title: Title(clone_text(&section.title.0)),
                        children: vec![],
                    });
                    let mut next = path;
                    next.push(index);
                    stack.extend(section.blocks.iter().rev().map(|b| (b, next.clone())));
                }
                Block::List(v) | Block::Quote(v) => {
                    stack.extend(v.iter().rev().map(|b| (b, path.clone())))
                }
                _ => (),
            }
        }
        result
    }
    fn code(&self, place: &Place) -> Vec<Code> {
        let mut all = vec![];
        walk(&self.0, &Place::default(), &mut all);
        all.into_iter()
            .filter_map(|(block, here)| {
                if !here.0.starts_with(&place.0) {
                    return None;
                }
                match block {
                    Block::Code(c) => Some(Code {
                        language: c.language.clone(),
                        text: clone_text(&c.text),
                    }),
                    _ => None,
                }
            })
            .collect()
    }
    fn references(&self, place: &Place) -> Vec<Reference> {
        let mut all = vec![];
        walk(&self.0, &Place::default(), &mut all);
        all.into_iter()
            .filter(|(_, here)| here.0.starts_with(&place.0))
            .flat_map(|(block, _)| block_refs(block))
            .map(|r| Reference {
                text: clone_text(&r.text),
                target: match &r.target {
                    Target::Url(s) => Target::Url(s.clone()),
                    Target::Place(p) => Target::Place(clone_place(p)),
                },
            })
            .collect()
    }
    fn search(&self, kind: Kind, pattern: &Pattern) -> Vec<Place> {
        let mut all = vec![];
        walk(&self.0, &Place::default(), &mut all);
        let mut result = vec![];
        for (b, p) in all {
            let values = match (&kind, b) {
                (Kind::Headings, Block::Section(s)) => vec![plain(&s.title.0)],
                (Kind::Statements, Block::Statement(t)) => vec![plain(t)],
                (Kind::Code, Block::Code(c)) => vec![plain(&c.text)],
                (Kind::References, _) => block_refs(b)
                    .iter()
                    .flat_map(|r| {
                        [
                            plain(&r.text),
                            match &r.target {
                                Target::Url(s) => s.clone(),
                                Target::Place(p) => {
                                    p.0.iter().map(plain).collect::<Vec<_>>().join("/")
                                }
                            },
                        ]
                    })
                    .collect(),
                _ => vec![],
            };
            if values.iter().any(|s| s.contains(&pattern.0)) && !result.contains(&p) {
                result.push(p);
            }
        }
        result
    }
    fn edit(&mut self, edit: Edit) -> Result<Document, Refusal> {
        let place = match &edit {
            Edit::Insert { place, .. }
            | Edit::Replace { place, .. }
            | Edit::Remove { place, .. } => place,
        };
        let selected = resolve(self, place)?;
        match &edit {
            Edit::Insert { block, .. } | Edit::Remove { block, .. } => {
                check_blocks(std::slice::from_ref(block))
            }
            Edit::Replace { old, new, .. } => check_blocks(std::slice::from_ref(old))
                .and_then(|_| check_blocks(std::slice::from_ref(new))),
        }
        .map_err(|e| refusal(RefusalKind::Invalid, place, &e.to_string()))?;
        let mut updated = selected.to_vec();
        match &edit {
            Edit::Insert { block, .. } => updated.push(block.clone()),
            Edit::Replace { old, .. } | Edit::Remove { block: old, .. } => {
                let indices = updated
                    .iter()
                    .enumerate()
                    .filter(|(_, b)| *b == old)
                    .map(|(i, _)| i)
                    .collect::<Vec<_>>();
                let index = match indices.as_slice() {
                    [] => {
                        return Err(refusal(
                            RefusalKind::Missing,
                            place,
                            "exact old block absent",
                        ))
                    }
                    [one] => *one,
                    _ => {
                        return Err(refusal(
                            RefusalKind::Ambiguous,
                            place,
                            "exact old block repeats",
                        ))
                    }
                };
                if let Edit::Replace { new, .. } = &edit {
                    updated[index] = new.clone();
                } else {
                    updated.remove(index);
                }
            }
        }
        fn change(
            blocks: &[Block],
            path: &Place,
            wanted: &Place,
            updated: &[Block],
            owner: bool,
        ) -> Vec<Block> {
            if owner && path == wanted {
                return updated.to_vec();
            }
            blocks
                .iter()
                .map(|b| match b {
                    Block::Section(s) => {
                        let mut here = path.clone();
                        here.0.push(s.title.0.clone());
                        Block::Section(Section {
                            title: s.title.clone(),
                            blocks: change(&s.blocks, &here, wanted, updated, true),
                        })
                    }
                    Block::List(v) => Block::List(change(v, path, wanted, updated, false)),
                    Block::Quote(v) => Block::Quote(change(v, path, wanted, updated, false)),
                    _ => b.clone(),
                })
                .collect()
        }
        let result = Document(change(&self.0, &Place::default(), place, &updated, true));
        result
            .print()
            .map_err(|e| refusal(RefusalKind::Invalid, place, &e.to_string()))?;
        *self = result.clone();
        Ok(result)
    }
}
