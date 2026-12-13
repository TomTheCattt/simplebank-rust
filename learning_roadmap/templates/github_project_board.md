# 📋 GitHub Project Board Template

> Tạo GitHub Project (classic hoặc new) với columns sau. Dùng cho repo `simplebank-rust` hoặc repo riêng `rust-learning`.

---

## Columns (Kanban)

| Column | Mô tả | Automation |
|--------|-------|------------|
| **📚 Backlog** | Tất cả tasks từ roadmap | Manual add |
| **🎯 This Week** | Tasks commit cho tuần này | Move from Backlog mỗi Monday |
| **🔄 In Progress** | Đang làm | Auto khi assign PR |
| **👀 Code Review** | PR opened, chờ review | Auto khi PR opened |
| **✅ Done** | Merged + deployed | Auto khi PR merged |
| **📦 Archive** | Completed phases | Manual move cuối phase |

---

## Issue Templates

### 1. Learning Task (Phase X - Chapter Y)
```markdown
## 📖 Learning Task: Phase 01 - Ch 9 Error Handling

### Chapter/Section
- Ch 9.1: panic! vs Result
- Ch 9.2: Result, ?, error propagation

### Goals
- [ ] Read chapter + run examples
- [ ] Answer deep-dive questions in notes.md
- [ ] Complete exercise: Custom error type với thiserror

### Deliverable
- `bank-error` crate: AppError enum + From impls

### Time Estimate
- Reading: 2h
- Exercises: 3h
- Notes: 1h

### Definition of Done
- [ ] `cargo test` pass
- [ ] `cargo doc` pass
- [ ] Notes updated
- [ ] Can explain "Why Result over exceptions?" to peer
```

### 2. Deliverable Milestone
```markdown
## 🎯 Milestone: Phase 01 Deliverable - bank-error crate

### Requirements
- [ ] `AppError` enum: NotFound, Validation, Database, Internal, Unauthorized
- [ ] `From<sqlx::Error>` implementation
- [ ] `ErrorContext` trait (anyhow-like)
- [ ] 100% test coverage
- [ ] `cargo doc --no-deps` pass

### Acceptance Criteria
- [ ] Builds without warnings
- [ ] All tests pass
- [ ] Documentation generated
- [ ] Used in next phase crate
```

### 3. Weekly Review
```markdown
## 📅 Weekly Review - Week X

### Completed This Week
- [ ] Task 1
- [ ] Task 2

### Blockers / Struggles
- 

### Adjustments for Next Week
- 

### Time Tracking
- Reading: ___h
- Coding: ___h
- Notes: ___h
- Total: ___h
```

---

## Labels

| Label | Color | Use For |
|-------|-------|---------|
| `phase-01` | 🔵 Blue | Foundation tasks |
| `phase-02` | 🟢 Green | Testing & I/O |
| `phase-03` | 🟡 Yellow | Functional |
| `phase-04` | 🟠 Orange | Smart Pointers |
| `phase-05` | 🔴 Red | Async |
| `phase-06` | 🟣 Purple | Web Server |
| `phase-07` | ⚫ Black | SimpleBank Port |
| `phase-08` | ⚪ Gray | gRPC + Prod |
| `deliverable` | 🟢 | Milestone deliverables |
| `blocker` | 🔴 | Stuck, need help |
| `review-needed` | 🟡 | Code review pending |
| `good-first-issue` | 🟢 | Easy entry tasks |

---

## Milestones (GitHub Milestones)

| Milestone | Due Date | Issues |
|-----------|----------|--------|
| Phase 01: Foundation | Week 3 | #1-#10 |
| Phase 02: Testing & I/O | Week 5 | #11-#18 |
| Phase 03: Functional | Week 7 | #19-#25 |
| Phase 04: Smart Pointers | Week 10 | #26-#35 |
| Phase 05: Async | Week 14 | #36-#48 |
| Phase 06: Web Server | Week 18 | #49-#62 |
| Phase 07: SimpleBank HTTP | Week 26 | #63-#85 |
| Phase 08: gRPC + Prod | Week 34 | #86-#110 |

---

## Automation Ideas (GitHub Actions)

```yaml
# .github/actions/weekly-reminder.yml
name: Weekly Reminder
on:
  schedule:
    - cron: '0 9 * * 1'  # Monday 9AM
jobs:
  remind:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/github-script@v7
        with:
          script: |
            // Create "This Week" issues from Backlog
            // Post summary to Discord/Slack
```

---

## Project Views (GitHub Projects v2)

### View 1: By Phase (Group by `phase-*` label)
### View 2: By Status (Kanban board)
### View 3: By Assignee (if pair programming)
### View 4: Timeline (Gantt-like)

---

## Setup Commands

```bash
# Tạo repo learning (optional)
gh repo create rust-learning --private --clone

# Tạo project
gh project create --title "Rust Learning Roadmap" --body "6-9 month plan"

# Tạo milestones
for i in {1..8}; do
  gh api repos/:owner/:repo/milestones -f title="Phase 0$i" -f due_date="2025-XX-XX"
done
```
