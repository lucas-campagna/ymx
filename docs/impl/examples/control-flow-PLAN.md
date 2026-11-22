# control-flow - Implementation Plan

## Project Purpose
Demonstrates $if, $when, ternary expressions, and conditional rendering in loops.

## Files to Create/Update

### 1. components.yml (EXISTS - verify/enhance)
Should contain:
- `card`: from div, class "card", children with h3 (title) and p (content)
- `badge`: from span, class with type interpolation, children with label
- Data definitions for demos:
  - `user`: loggedIn (bool), name (string), role (string: admin/editor/viewer), active (bool)
  - `items`: array of objects with name, value, active
  - `count`: number

### 2. main.yml (EXISTS - verify/enhance)
Should:
- `_use: components`
- Define `main` component as entry point
- Demonstrate:
  1. **$if - Conditional Rendering**: Show different content based on user.loggedIn
  2. **$when - Multiple Conditions**: Switch on user.role with cases for admin/editor/viewer and default
  3. **Ternary Expressions**: Inline conditionals for status, role display, count display
  4. **Loops with Conditionals**: $map over items with $if filtering active items

### 3. README.md (EXISTS)
# Control Flow
Demonstrates $if, $when, and conditional rendering in YMX.

---

## Verification Checklist
- [ ] components.yml has card, badge, and data definitions
- [ ] main.yml has `_use: components` and main component
- [ ] Demonstrates $if with $else
- [ ] Demonstrates $when with multiple cases and default (*)
- [ ] Demonstrates ternary expressions in interpolation
- [ ] Demonstrates $map with nested $if
- [ ] Renders without errors in playground