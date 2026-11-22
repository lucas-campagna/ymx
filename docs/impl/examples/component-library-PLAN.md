# component-library - Implementation Plan

## Project Purpose
A comprehensive reusable component library for YMX - the "standard library" of components.

## Files to Create/Update

### 1. components.yml (MUST CREATE - extract from main.yml)
Should contain ALL reusable components from current main.yml:
- **Buttons**: btn, iconBtn, btnGroup
- **Forms**: input, textarea, select, option, formGroup, checkbox, radio, switch
- **Cards**: card, cardHeader, cardBody, cardFooter, cardGrid
- **Alerts**: alert, alertIcon, alertMessage, alertClose
- **Badges**: badge
- **Avatars**: avatar
- **Dropdowns**: dropdown, dropdownToggle, dropdownMenu, dropdownItem
- **Modals**: modal, modalHeader, modalBody, modalFooter
- **Tabs**: tabs, tabList, tab, tabPanels, tabPanel
- **Tooltips**: tooltip, tooltipTrigger, tooltipContent
- **Tables**: table, thead, tbody, tr, th, td
- **Navigation**: navbar, navLink, breadcrumb, pagination
- **Layout**: container, row, col, flexContainer, flexItem, gridContainer, gridItem
- **Typography**: heading, paragraph, blockquote, code, pre
- **Feedback**: spinner, progress, skeleton, toast

### 2. main.yml (EXISTS - MUST REFACTOR)
Should:
- `_use: components`
- Define `main` component as entry point
- Showcase ALL components in organized documentation-style sections:
  - Each component category in its own section
  - Live examples with different prop combinations
  - Code snippets showing usage

### 3. README.md (EXISTS)
# Component Library
A comprehensive reusable component library for YMX including buttons, forms, cards, alerts, modals, and more.

---

## Verification Checklist
- [ ] components.yml created with ALL component definitions
- [ ] main.yml has `_use: components` and main component
- [ ] Showcase page renders all component categories
- [ ] Each component shows multiple variants
- [ ] Renders without errors in playground
- [ ] HTML output is comprehensive and well-structured