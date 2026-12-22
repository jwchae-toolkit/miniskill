# Ingest Guide
## 1. Path
- original file `*.*` in `raw/`
- ingested file `*.md` in `ingested/`
- 1:1 mapping, same file name

## 2. Toolkit
- do minimize temporary files
    + do write them in `<scratchpad>/<file name>/`
    + don't delete files, because `rm` blocks workflow
    + do report the total size of temporary files after work
- do run a tool without arguments for its usage
    + `tk crop`: crop a region of a PDF page to an image
    + `tk syntax`: check syntax of ingested files

## 3. Format
- do use frontmatter
    + `ingested_at: yyyy-mm-dd`
- do use headers, bullet points, numbered lists, tables, code blocks only
    + do use bullet points and numbered lists up to 3 levels (-, +, *, 1.), 4-space indent
    + don't use bold, italic, en/em dashes, any other decoratives
        * do replace dashes in source with `-`
        * do keep bold in source tables
    + do write equations in LaTeX `$...$`
- do follow original section structure and terms
- do extract only images that cannot be represented in text
    + don't extract decorative images
    + don't extract diagrams, represent them in mermaid code blocks
        * do name unlabeled nodes minimally, such as `U1`
        * do extract diagrams too dense for mermaid as images, such as large networks
    + do crop only the figure region, such as a plot
        * don't edit cropped images
        * do minimize surrounding text without cutting the figure
    + do save to `ingested/img/<file name>_<page|slide number>_<n>.<jpg|png>`
    + do embed as `![<source caption>](<img/...>)`, leave empty if no caption

### 3.1 pptx
- don't specify slide number

## 4. Style
- don't oversimplify
- don't add or correct something under agent's own decisions
    + don't add group labels, use source sentences as parent bullets
    + if there are suggestions, ask user directly
- do write concise like this guide

## 5. Secondary References
- do collect references cited in raw files into `ingested/ref/`
    + do collect only open access full texts
        * e.g. arXiv, publisher OA, KCI
    + don't use copies posted by third parties, such as someone else's course reading list
    + don't collect paywalled or login-required files
    + don't auto-collect tertiary references
- do name files `<year>_<first author>_<short title>.pdf`
    + do write `<short title>` in kebab-case
- do link collected references in References section
    + e.g. `[2023_Park_generative-agents](ref/2023_Park_generative-agents.pdf)`
- do report uncollected references to user

## 6. Final check
- do reflect to check guideline compliance after ingestion done
    + correct and repeat until there's no violations
- do run `tk syntax markdown <file>` on each ingested file
- don't ask details that don't affect usage of ingested files
    + do decide them consistently across files

## 7. Process
- do parallelize per file, if possible

## 8. Delegated Details
- do decide details yourself; deviate from this guide only with a reason, and report it
- do keep the source language
- do keep symbols that carry meaning, such as check marks in a table; drop decorative ones
    + e.g. `~~...~~` for excluded
- do turn bold lead-in titles of web essays into headers, and keep their external links
- do write numbered references as `- [n] ...`, and footnotes in a Notes section in source order
- do keep source typos and inconsistencies
- do save screenshots as JPEG quality 85 when the PNG would exceed 300 KB; keep charts and line art as PNG
- do shorten long illustrative examples that exist only as images, with a bullet saying so
- do read scanned PDFs page by page as images
- do link the same work in another venue or version, and say so next to the link
