# string-manipulation - Implementation Plan

## Project Purpose
Demonstrates string operations and template interpolation in YMX: upper, lower, trim, split, join, length, slice, replace, startsWith, endsWith, includes.

## Files to Create/Update

### 1. components.yml (MUST CREATE)
Should contain:
- `card`: from div, class "card", children with h3 (title) and p (content)
- `codeBlock`: from pre, class "code-block", children with code element
- `section`: from section, class "string-section", children with h2 (title) and content
- `table`: from table, class "string-table", children with thead (headers) and tbody (rows)
- `tr`: from tr, children with td cells
- `th`: from th, children with label
- `td`: from td, children with value

### 2. main.yml (EXISTS - MUST REFACTOR)
Current main.yml has all logic inline. Should:
- `_use: components`
- Define `main` component as entry point
- Use components from components.yml
- Demonstrate organized in sections:
  1. **String Operations Table**: Using table component to show input → operation → result for:
     - upper, lower, trim, split, join, length, slice, replace, startsWith, endsWith, includes
  2. **Template Interpolation**: Nested interpolation examples
     - `${upper(name)} v${version}`
     - `Welcome to ${upper(${name})} v${version}!`

### 3. README.md (EXISTS)
# String Manipulation
Demonstrates string operations and template interpolation in YMX.

---

## Verification Checklist
- [ ] components.yml created with card, codeBlock, section, table, tr, th, td
- [ ] main.yml has `_use: components` and main component
- [ ] String operations displayed in table format
- [ ] Template interpolation with nesting demonstrated
- [ ] All built-in string functions work
- [ ] Renders without errors in playground