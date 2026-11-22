# map-reduce - Implementation Plan

## Project Purpose
Demonstrates array transformation and aggregation using $map and $reduce builtins.

## Files to Create/Update

### 1. components.yml (MUST CREATE)
Should contain:
- `card`: from div, class "card", children with h3 (title) and p (content)
- `codeBlock`: from pre, class "code-block", children with code element
- `section`: from section, class "map-reduce-section", children with h2 (title) and content
- `table`: from table, class "data-table", children with thead, tbody
- `tr`: from tr
- `th`: from th
- `td`: from td

### 2. main.yml (EXISTS - MUST REFACTOR)
Current main.yml has all logic inline. Should:
- `_use: components`
- Define `main` component as entry point
- Define sample data in main.yml (or components.yml):
  - `numbers`: [1,2,3,4,5,6,7,8,9,10]
  - `users`: array of {name, age, score}
  - `products`: array of {name, price, category}
- Demonstrate organized in sections:
  1. **$map Examples**: doubled, squared, names, upperNames, withBonus, expensive, electronics
  2. **$reduce Examples**: sum, product, maxScore, totalPrice, byCategory, concatNames
  3. **Chained Operations**: $map then $reduce combinations
  4. **Edge Cases**: $reduce([]) → null, single element arrays

Each section uses `section` component with `codeBlock` for showing expressions and `table` for tabular results.

### 3. README.md (EXISTS)
# $map / $reduce
Demonstrates array transformation and aggregation using $map and $reduce.

---

## Verification Checklist
- [ ] components.yml created with all components
- [ ] main.yml has `_use: components` and main component
- [ ] Sample data defined (numbers, users, products)
- [ ] $map examples: transformation, filtering, object mapping
- [ ] $reduce examples: sum, product, max, group by, concatenation
- [ ] Chained $map → $reduce demonstrated
- [ ] Edge cases shown
- [ ] Renders without errors in playground