# components-basics - Implementation Plan

## Project Purpose
Comprehensive reusable component library demonstrating: buttons, forms, cards, alerts, modals, dropdowns, tabs, tooltips, tables, avatars, badges.

## Files to Create/Update

### 1. components.yml (EXISTS - verify/enhance)
Should contain these reusable components:

**Buttons:**
- `btn`: button with variant (primary/secondary/success/danger/warning/info), size (sm/md/lg), block, disabled
- `iconBtn`: icon button with variant

**Form Inputs:**
- `input`: text/email/password with placeholder, value, invalid state, disabled
- `textarea`: with placeholder, value, rows
- `select`: with options children
- `option`: value, label
- `formGroup`: label, input component, error message

**Cards:**
- `card`: title, content, footer, action
- `cardGrid`: array of cards

**Alerts:**
- `alert`: type (info/success/warning/error), icon, message, dismissible

**Other:**
- `badge`: variant, text
- `avatar`: size, image URL, initials
- `dropdown`: trigger, items array
- `dropdownItem`: href, label
- `modal`: open state, title, content, footer
- `tabs`: tabs array, panels array
- `tab`: label, active state
- `tabPanel`: content, active state
- `tooltip`: trigger, content
- `table`: headers array, rows array
- `th`: label
- `td`: value
- `tr`: cells array

### 2. main.yml (EXISTS - verify/enhance)
Should:
- `_use: components`
- Define `main` component as entry point
- Showcase ALL components in organized sections:
  - Buttons (variants, sizes, block, disabled)
  - Form Inputs (text, email, password, textarea, select)
  - Cards (basic, with footer, grid)
  - Alerts (basic, with icons)
  - Other components as appropriate

### 3. README.md (EXISTS)
# Components Basics
Demonstrates reusable components with parameters: buttons, cards, inputs, alerts, and modals.

---

## Verification Checklist
- [ ] components.yml has ALL component definitions listed above
- [ ] main.yml has `_use: components` and main component
- [ ] main.yml showcases every component category
- [ ] Renders without errors in playground
- [ ] HTML output shows all components properly