# math-expressions - Implementation Plan

## Project Purpose
Demonstrates mathematical operations in YMX including basic arithmetic, geometry, number formatting, and Math utilities.

## Files to Create/Update

### 1. components.yml (MUST CREATE)
Should contain:
- `card`: from div, class "card", children with h3 (title) and p (content)
- `codeBlock`: from pre, class "code-block", children with code element
- `section`: from section, class "math-section", children with h2 (title) and content

### 2. main.yml (EXISTS - MUST REFACTOR)
Current main.yml has all logic inline. Should:
- `_use: components`
- Define `main` component as entry point
- Use components from components.yml
- Demonstrate organized in sections:
  1. **Basic Calculator**: a=10, b=5 → sum, diff, product, quotient, power, modulo
  2. **Geometry**: pi, radius → area, circumference, volume
  3. **Number Formatting**: name, version, price, tax → display, total, formatted
  4. **Math Utilities**: random, randomInt, min, max, abs, sqrt, round, floor, ceil

Each section uses `section` component with `codeBlock` for showing expressions and results.

### 3. README.md (EXISTS)
# Math Expressions
Demonstrates mathematical operations in YMX including basic operations, geometry, and utilities.

---

## Verification Checklist
- [ ] components.yml created with card, codeBlock, section
- [ ] main.yml has `_use: components` and main component
- [ ] All 4 sections demonstrated
- [ ] Mathematical expressions use ${...} syntax correctly
- [ ] Math.* functions work (random, floor, ceil, sqrt, etc.)
- [ ] Renders without errors in playground