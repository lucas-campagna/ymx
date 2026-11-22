# pdf-generation - Implementation Plan

## Project Purpose
Demonstrates PDF generation with custom headers, footers, and page layouts using ironpress.

## Files to Create/Update

### 1. components.yml (MUST CREATE)
Should contain:
- **Page Template**: pageTemplate (title, lang, children), headContent, bodyContent
- **Header/Footer**: pageHeader (left, center, right), pageFooter (left, center, right, pageNumber)
- **Content Blocks**: coverPage, tableOfContents, chapter, section, paragraph, pageBreak
- **Styling**: pageStyle (CSS for @page, margins, headers, footers)

### 2. main.yml (EXISTS - MUST REFACTOR)
Should:
- `_use: components`
- Define `main` component as entry point
- Build a complete multi-page document:
  1. **Cover Page**: Title, subtitle, author, date
  2. **Table of Contents**: Auto-generated (placeholder)
  3. **Chapter 1**: Multiple sections with headings, paragraphs
  4. **Chapter 2**: With code blocks, tables, lists
  5. **Appendix**: Additional content
- Configure PDF options:
  - Page size: A4
  - Margins: 2cm top/bottom, 1.5cm left/right
  - Header: Document title (top-center), chapter name (top-left)
  - Footer: Page number (bottom-center), date (bottom-right)
  - Page numbering: Roman for front matter, Arabic for body

### 3. README.md (EXISTS)
# PDF Generation
Demonstrates PDF generation with custom headers, footers, and page layouts using ironpress.

---

## Verification Checklist
- [ ] components.yml created with page template components
- [ ] main.yml has `_use: components` and main component
- [ ] Multi-page document structure
- [ ] Custom headers with dynamic content (chapter title)
- [ ] Custom footers with page numbers
- [ ] Page breaks between chapters
- [ ] Cover page separate from content
- [ ] Renders without errors in playground
- [ ] PDF output generates correctly via asPdf()