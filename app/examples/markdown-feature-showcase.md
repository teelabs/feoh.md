# FeOH Markdown feature showcase

Use this document to inspect the viewer, its document themes, navigation, zoom,
copy controls, and HTML export. The first sections exercise features the app is
configured to support. The final section contains experiments and known limits;
those cases are observations to make, not promises that they will render.

The table of contents should list headings from H1 through H6. Try navigating
between sections, changing the document theme, zooming in and out, resetting
zoom to 100%, copying code, and exporting HTML. Reopen the exported file in a
browser and compare it with the preview.

## Headings and navigation

### Level 3: a nested section

#### Level 4: one level deeper

##### Level 5: another level

###### Level 6: the deepest Markdown heading

This paragraph belongs under the level 6 heading. Select each heading in the
navigation panel and check that the preview moves to the intended section.

### Repeated heading

First occurrence: use the navigation panel to jump here.

### Repeated heading

Second occurrence: it should be possible to navigate here separately.

## Paragraphs and inline formatting

A paragraph can contain **bold**, *italic*, ***bold italic***, ~~strikethrough~~,
`inline code`, and ordinary punctuation. Literal Markdown characters can be
escaped: \*not italic\*, \[not a link\], and \`not code\`.

This is a second paragraph. A single newline within it
should normally stay in the same paragraph.

This line ends with a backslash.\
This line should begin after a hard line break.

Inline code may contain Markdown characters: `a * b`, `x < y`, and `a | b`.
A longer backtick delimiter allows a backtick inside: ``use `code` here``.

## Links and references

[FeOH repository](https://github.com/teelabs/feoh.md) is an external link; it
should open in the system browser. [Jump to the table](#tables) stays in the
document. An explicit autolink: <https://example.com>. A GFM-style bare URL:
https://example.com/path?view=markdown&mode=preview.

A [reference link][sample-reference] and the same [reference again][sample-reference].

[sample-reference]: https://example.com "Reference link title"

## Lists

- First unordered item
- Second item, with **formatting** and `inline code`
  - Nested unordered item
  - Another nested item
    - A third level
- Final unordered item

1. First numbered item
2. Second numbered item
   1. First nested item
   2. Second nested item
3. Third numbered item

A list starting at a value other than one:

7. Seven
8. Eight
9. Nine

A loose list has multiple paragraphs in an item:

- First item, first paragraph.

  First item, second paragraph.

- Second item.

### Task lists

- [ ] Unchecked task
- [x] Completed task
- [ ] Task with a nested list
  - [x] Completed nested task
  - [ ] Unchecked nested task

## Block quotes and dividers

> A block quote can contain **bold**, a [link](https://example.com), and
> multiple lines.
>
> > A nested block quote.
>
> - A list inside the quote
> - Another quoted item

A horizontal rule follows:

---

## Tables

| Feature | Expected appearance | Result |
| :--- | :---: | ---: |
| Left aligned | text on the left | 1 |
| Center aligned | centered text | 22 |
| Right aligned | numbers on the right | 333 |
| Inline formatting | **bold**, *italic*, `code` | ~~old~~ |
| Escaped pipe | `a \| b` | 4 |

A wider table can be used to inspect horizontal overflow:

| Short | Longer heading | Another heading | Last column |
| --- | --- | --- | --- |
| A | A moderately long value that should remain readable | Another long value for the column | End |

## Code blocks and copy controls

Each code block should remain readable in light and dark document themes. Use
its Copy control and paste into a text editor to compare the original content,
including indentation, punctuation, and blank lines.

```rust
fn main() {
    let values = [1, 2, 3];
    for value in values {
        println!("value = {value}");
    }
}
```

```python
def greet(name: str) -> str:
    return f"Hello, {name}!"

print(greet("FeOH"))
```

```json
{
  "name": "FeOH",
  "enabled": true,
  "numbers": [1, 2, 3],
  "message": "<safe text> & symbols"
}
```

```bash
printf '%s\n' 'A shell example'
```

The following short samples exercise the other configured language labels:

```javascript
const greet = name => `Hello, ${name}!`;
```

```typescript
const count: number = 3;
```

```toml
[viewer]
theme = "github-light"
```

```yaml
viewer:
  theme: github-light
```

```sh
printf '%s\n' "Hello"
```

```c
int main(void) { return 0; }
```

```cpp
int main() { return 0; }
```

```go
func main() { println("Hello") }
```

```java
class Example { int count = 3; }
```

```ruby
puts "Hello"
```

```html
<strong>Example HTML source</strong>
```

```css
.example { color: blue; }
```

```sql
SELECT name FROM documents WHERE active = TRUE;
```

```
A plain fenced block without a language.
    Indentation should be preserved.
<tags> are text here, not HTML.
```

    An indented code block.
    Its spaces and line breaks should remain visible.

````markdown
A code block containing a shorter fence:

```text
inner fence
```
````

## Images

This local SVG is part of the repository. Check its size and whether its shapes
are visible. Servo currently has known limitations with text inside SVG images.
HTML export should copy the referenced local image into an adjacent assets
folder.

![FeOH preview sample](preview-sample.svg "Local repository image")

A missing local image is intentional; the app should remain usable:

![Intentional missing image](missing-showcase-image.png)

## Footnotes

This sentence has a footnote.[^first] Another footnote contains formatting.[^second]

[^first]: This is the first footnote.
[^second]: A footnote with **bold**, `code`, and a [link](https://example.com).

## HTML and sanitization

Basic safe HTML can appear in Markdown: <strong>strong text</strong>,
<em>emphasis</em>, <kbd>Ctrl</kbd> + <kbd>O</kbd>, and <br>a line break.

The following is a harmless sanitization probe. The event handler must not run;
the linked text should still be understandable if the attribute is removed.

<a href="https://example.com" onclick="console.log('unexpected handler')">Link with a disallowed event handler</a>

GFM tagfilter probe: the following tag should be shown or neutralized rather
than create an editable text area:

<textarea>Do not turn this into an active text area.</textarea>

## Mermaid diagrams

The Servo preview renders supported Mermaid fences locally as images. Diagram
syntax or layouts not supported by its native renderer may fall back to source.
The original source should be available from the diagram Copy control. Exported
HTML uses the bundled Mermaid runtime, so its supported syntax and visual layout
may differ from the Servo preview.

### Flowchart: top to bottom

```mermaid
flowchart TD
    Start[Open Markdown] --> Parse[Parse document]
    Parse --> Decision{Mermaid fence?}
    Decision -->|Yes| Diagram[Render diagram]
    Decision -->|No| Text[Render Markdown]
    Diagram --> Done[Show preview]
    Text --> Done
```

### Flowchart: left to right and subgraph

```mermaid
flowchart LR
    A[Author] --> B[Markdown]
    subgraph Viewer
        B --> C[Renderer]
        C --> D[Preview]
    end
    D --> E[HTML export]
```

### Sequence diagram

```mermaid
sequenceDiagram
    participant User
    participant Viewer
    participant Renderer
    User->>Viewer: Open a document
    Viewer->>Renderer: Render Markdown
    Renderer-->>Viewer: Return preview
    Viewer-->>User: Show document
```

### State diagram

```mermaid
stateDiagram-v2
    [*] --> Closed
    Closed --> Open: open file
    Open --> Updated: edit file
    Updated --> Open: refresh
    Open --> [*]: close
```

### Class diagram

```mermaid
classDiagram
    class Document {
        +String title
        +open()
    }
    class Renderer {
        +render()
    }
    Document --> Renderer : uses
```

### Entity relationship diagram

```mermaid
erDiagram
    AUTHOR ||--o{ DOCUMENT : writes
    DOCUMENT ||--o{ SECTION : contains
    AUTHOR {
        string name
    }
    DOCUMENT {
        string title
    }
```

### Pie chart

```mermaid
pie title Example work
    "Writing" : 45
    "Review" : 30
    "Testing" : 25
```

## Exploratory cases and known limits

These cases may render differently, fall back to their source, or be unsupported.
Their purpose is to make gaps easy to spot and report.

### Mermaid: mind map

```mermaid
mindmap
  root((Markdown))
    Content
      Headings
      Lists
    Diagrams
      Flowchart
      Sequence
```

### Mermaid: timeline

```mermaid
timeline
    title Example timeline
    2024 : Planning
    2025 : Implementation
    2026 : Review
```

### Mermaid: malformed input

The app should stay responsive and preserve useful source or error information.

```mermaid
flowchart TD
    A[Unclosed node --> B
```

### Mermaid: raw HTML block

The current Servo native preview renderer processes fenced Mermaid blocks. This
raw HTML form is a compatibility probe and may remain as source.

<pre lang="mermaid"><code>graph TD
    RawHTML --&gt; Preview
</code></pre>

### Extended Markdown syntax

These are deliberately exploratory; the app does not enable every Markdown
extension.

- Highlight syntax: ==highlighted text==
- Superscript syntax: x^2^
- Subscript syntax: H~2~O
- Math syntax: $E = mc^2$
- Heading attributes: `# Title {#custom-id}`
- Definition list syntax:

  Term
  : Definition

- Emoji shortcode: :smile:
- Automatic issue reference: #123

### Long content and wrapping

A long unbroken token tests overflow:

`abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789`

```text
This_is_a_deliberately_long_unbroken_code_line_0123456789_abcdefghijklmnopqrstuvwxyz_0123456789_abcdefghijklmnopqrstuvwxyz_0123456789_abcdefghijklmnopqrstuvwxyz
```

End of showcase. Return to the top using the table of contents and verify that
zoom reset, theme changes, and export still work after viewing the examples.
