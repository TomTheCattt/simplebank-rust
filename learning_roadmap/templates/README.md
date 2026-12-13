# 📁 Templates Folder

Tất cả template files cho learning roadmap.

---

## Files

| File | Mục đích | Cách dùng |
|------|----------|-----------|
| `notes_template.md` | Template ghi chú cho mỗi phase | Copy vào phase folder → rename `notes.md` |
| `github_project_board.md` | GitHub Project board setup | Setup GitHub Project + Issues + Milestones |
| `daily_review.md` | Daily reflection (5-10 min) | Copy daily vào journal/Obsidian |
| `weekly_review.md` | Weekly deep review (30-45 min) | Thực hiện mỗi Chủ Nhật |
| `phase_deliverable_checklist.md` | Checklist deliverable cho phase | Copy vào phase folder → track progress |

---

## Quick Setup

### 1. Phase Notes (mỗi phase)
```bash
# Đã tự động copy notes.md vào mỗi phase folder
# Chỉ cần mở và điền:
code learning_roadmap/phase01-foundation/notes.md
```

### 2. GitHub Project Board
```bash
# Tạo repo learning (optional)
gh repo create rust-learning --private

# Tạo project
gh project create --title "Rust Learning Roadmap"

# Tạo milestones từ template
# Copy labels, columns từ github_project_board.md
```

### 3. Daily/Weekly Review (Obsidian/Notion)
```bash
# Tạo template trong Obsidian/Notion
# Daily: Copy daily_review.md → daily note template
# Weekly: Copy weekly_review.md → weekly note template
```

### 4. Phase Deliverable Checklist
```bash
# Copy vào phase folder khi bắt đầu
cp templates/phase_deliverable_checklist.md learning_roadmap/phase01-foundation/DELIVERABLE_CHECKLIST.md
# Edit với phase-specific requirements
```

---

## Quick Start Script

```bash
# Từ root learning_roadmap:
./quickstart.sh 01    # Phase 1
./quickstart.sh 05    # Phase 5
# etc.
```

Script sẽ hiển thị:
- Phase overview
- Deliverable
- Rust Book chapters
- Quick actions
