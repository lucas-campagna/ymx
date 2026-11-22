# hello-world - Implementation Plan

## Project Purpose
Basic YMX example demonstrating components, templates, and `_use` imports.

## Files to Create/Update

### 1. components.yml (EXISTS - verify content)
Should contain:
- `card` component: `from: div`, class "card", children with h2 (title) and p (message) using interpolation
- `button` component: `from: button`, class with variant interpolation, children with label interpolation

### 2. main.yml (EXISTS - verify content)
Should:
- `_use: components`
- Define `main` component as entry point
- Demonstrate: component reuse with different props, template chains, interpolation

### 3. README.md (EXISTS)
# Hello World
A basic YMX example demonstrating components and templates.

---

## Verification Checklist
- [ ] components.yml has card and button components
- [ ] main.yml has `_use: components` and main component
- [ ] main.yml demonstrates component reuse with different props
- [ ] Renders without errors in playground