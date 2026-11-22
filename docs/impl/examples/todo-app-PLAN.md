# todo-app - Implementation Plan

## Project Purpose
A complete todo application with localStorage persistence, filtering, priority levels, and categories.

## Files to Create/Update

### 1. components.yml (MUST CREATE)
Should contain:
- **Layout**: appContainer, header, toolbar, taskList, taskItem, taskForm, modal, footer
- **Task Display**: taskCheckbox, taskTitle, taskDescription, taskMeta, taskActions
- **Form Fields**: input, textarea, select, dateInput, prioritySelect, categorySelect
- **UI**: btn, badge, icon, emptyState, statsBar

### 2. main.yml (EXISTS - MUST REFACTOR)
Should:
- `_use: components`
- Define `main` component as entry point
- Build complete todo app with:
  1. **State**: tasks (from localStorage), filter, sortBy, searchQuery, showForm, editingId
  2. **Task Model**: id, title, description, completed, priority (high/medium/low), category, dueDate, createdAt, updatedAt
  3. **Features**:
     - Add/Edit/Delete tasks
     - Mark complete/incomplete
     - Filter: All/Active/Completed
     - Sort: Date/Priority/Category/Alphabetical
     - Search by title/description
     - Categories with colors
     - Priority badges
     - Due dates with overdue highlighting
     - Statistics: total, active, completed
     - Clear completed
     - localStorage persistence
  4. **UI**:
     - Header with title and stats
     - Toolbar: search, filter, sort, add button
     - Task list with inline editing
     - Modal form for add/edit
     - Empty states
     - Keyboard shortcuts (Enter to add, Escape to close)

### 3. README.md (EXISTS)
# Todo App
A complete todo application with localStorage persistence, filtering, and priority levels.

---

## Verification Checklist
- [ ] components.yml created with all components
- [ ] main.yml has `_use: components` and main component
- [ ] Full CRUD with localStorage
- [ ] Filter, sort, search functionality
- [ ] Priority levels with visual badges
- [ ] Categories with colors
- [ ] Due dates with overdue indication
- [ ] Statistics display
- [ ] Keyboard accessible
- [ ] Renders without errors in playground