# html-layouts - Implementation Plan

## Project Purpose
Demonstrates HTML rendering with grids, cards, forms, and page layouts using semantic HTML.

## Files to Create/Update

### 1. components.yml (MUST CREATE)
Should contain layout primitives:
- **Page Structure**: page, header, nav, main, footer, section, article, aside
- **Navigation**: navbar, navbarBrand, navLinks, navItem, navLink
- **Grid System**: container, row, col (responsive: col, colMd, colLg, colXl)
- **Cards**: card, cardHeader, cardBody, cardFooter, cardImage, cardTitle, cardText, cardLink
- **Forms**: form, formGroup, label, input, textarea, select, option, button, checkbox, radio
- **Buttons**: btn (variants, sizes, block, outline)
- **Typography**: heading (h1-h6), paragraph, lead, blockquote, code, pre
- **Lists**: ul, ol, li, listGroup, listGroupItem
- **Tables**: table, thead, tbody, tr, th, td, caption
- **Media**: img, figure, figcaption, video, audio
- **Utilities**: divider, spacer, badge, alert, badge, tooltip, popover

### 2. main.yml (EXISTS - MUST REFACTOR)
Should:
- `_use: components`
- Define `main` component as entry point
- Build a complete example page demonstrating:
  1. **Page Layout**: header with nav, main content area, footer
  2. **Hero Section**: heading, paragraph, CTA buttons
  3. **Grid Layout**: 3-column responsive card grid
  4. **Form Section**: contact form with various input types
  5. **Content Sections**: article with headings, paragraphs, blockquote, code
  6. **Data Table**: sortable table with sample data
  7. **Footer**: links, copyright, social icons

### 3. README.md (EXISTS)
# HTML Layouts
Demonstrates HTML rendering with grids, cards, forms, and layouts.

---

## Verification Checklist
- [ ] components.yml created with all layout primitives
- [ ] main.yml has `_use: components` and main component
- [ ] Complete page structure rendered
- [ ] Responsive grid demonstrated
- [ ] Form with multiple input types
  [ ] Semantic HTML5 elements used
  [ ] Renders without errors in playground