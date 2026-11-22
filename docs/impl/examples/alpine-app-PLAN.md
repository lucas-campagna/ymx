# alpine-app - Implementation Plan

## Project Purpose
A complete Task Manager web application using Alpine.js for interactivity with localStorage persistence.

## Files to Create/Update

### 1. components.yml (MUST CREATE)
Should contain:
- **Layout**: appContainer, appHeader, appToolbar, appContent, appFooter
- **Task Components**: taskList, taskItem, taskForm, taskModal
- **UI Components**: btn, input, select, checkbox, badge, dropdown, modal
- **Filters**: filterTabs (All/Active/Completed), filterSelect

### 2. main.yml (EXISTS - MUST REFACTOR)
Should:
- `_use: components`
- Define `main` component as entry point
- Build complete Alpine.js app with:
  1. **State**: tasks array (from localStorage), filter, showAddModal, editingTask
  2. **Methods**: addTask, editTask, deleteTask, toggleComplete, clearCompleted, saveTasks
  3. **Lifecycle**: x-init to load from localStorage, x-effect to save
  4. **UI**:
     - Header: title + "New Task" button
     - Toolbar: filter tabs/select
     - Task List: each task with checkbox, title, description, priority badge, due date, edit/delete buttons
     - Add/Edit Modal: form with title, description, priority select, due date input
     - Empty state: message when no tasks
     - Footer: task count, clear completed button

### 3. README.md (EXISTS)
# Alpine.js Web App
A complete Task Manager web application using Alpine.js for interactivity with localStorage persistence.

---

## Verification Checklist
- [ ] components.yml created with all app components
- [ ] main.yml has `_use: components` and main component
- [ ] Alpine.js x-data with full state
- [ ] localStorage persistence (load on init, save on change)
- [ ] CRUD operations: Create, Read, Update, Delete tasks
- [ ] Filtering: All/Active/Completed
- [ ] Modal for add/edit
- [ ] Priority levels (high/medium/low) with badges
- [ ] Due dates
- [ ] Renders without errors in playground
- [ ] HTML output includes Alpine.js directives