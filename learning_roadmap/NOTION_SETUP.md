# 📝 Notion Setup Guide cho Rust Learning Roadmap

Hướng dẫn tạo database + templates trong Notion từ các file Markdown có sẵn.

---

## ⏱️ Thời gian: ~10 phút setup một lần

---

## 🗃️ Bước 1: Tạo Database "Rust Learning Log"

1. Mở Notion → **New page** (góc trái)
2. Chọn **Table - Full page**
3. Title: **`Rust Learning Log`**
4. Click **Add a property** thêm các cột sau:

| Property Name | Type | Options / Config |
|---------------|------|------------------|
| **Date** | **Date** | Default: Today |
| **Phase** | **Select** | Phase 01: Foundation, Phase 02: Testing & I/O, Phase 03: Functional, Phase 04: Smart Pointers, Phase 05: Async, Phase 06: Web Server, Phase 07: SimpleBank HTTP, Phase 08: gRPC + Production |
| **Type** | **Select** | Daily, Weekly, Monthly, Deliverable |
| **Hours** | **Number** | Format: Number with decimals |
| **Focus** | **Text** | Placeholder: "Ch 9.2 - ? operator" |
| **Status** | **Select** | 📚 Backlog, 🎯 This Week, 🔄 In Progress, 👀 Code Review, ✅ Done |
| **Mood** | **Select** | 😐 Neutral, 😊 Good, 😄 Great, 😰 Stressed, 😤 Frustrated |
| **Notes** | **URL** | Link to GitHub notes.md (optional) |

5. **Hide** cột không cần: Click tên cột → **Hide in table**
6. **Sort**: Date ▼ (newest first)

---

## 📄 Bước 2: Tạo Template "Daily Review"

### 2.1 Tạo template mới
1. Trong database → Click mũi tên cạnh **New** (góc trên phải) → **New template**
2. Title template: **`📅 Daily Review Template`**
3. Icon: 📅 (hoặc emoji bạn thích)

### 2.2 Copy nội dung từ file Markdown
Mở file: `/Users/tomthecat/simplebank-rust/learning_roadmap/templates/daily_review.md`

Copy **TOÀN BỘ NỘI DUNG** (Ctrl+A → Ctrl+C) → Paste vào body template Notion.

### 2.3 Format trong Notion
- **Headings**: Giữ nguyên `# ## ###` → Notion auto convert
- **Tables**: Notion KHÔNG hỗ trợ markdown table trực tiếp
  - Option A: Giữ text bảng làm reference
  - Option B: Tạo **Table - Inline** mới trong Notion, copy data thủ công
- **Checkboxes**: `- [ ]` → Notion auto thành checkbox
- **Code blocks**: Giữ nguyên ````rust` → Notion render syntax highlight

### 2.4 Thêm properties mặc định
Trong template → Click **⋮** (3 chấm) → **Default values for new pages**:
- **Type**: Daily
- **Status**: 🎯 This Week
- **Phase**: (chọn phase hiện tại)

### 2.5 Save
Click **← Back** (góc trái) để save template.

---

## 📅 Bước 3: Tạo Template "Weekly Review"

Tương tự Daily Review:

1. **New template** → Title: **`📊 Weekly Review Template`**
2. Copy từ: `/Users/tomthecat/simplebank-rust/learning_roadmap/templates/weekly_review.md`
3. Paste → Format
4. Default values:
   - **Type**: Weekly
   - **Status**: ✅ Done
5. Save

---

## 🎯 Bước 4: Tạo Template "Phase Deliverable Checklist"

1. **New template** → Title: **`🎯 Phase Deliverable Checklist`**
2. Copy từ: `/Users/tomthecat/simplebank-rust/learning_roadmap/templates/phase_deliverable_checklist.md`
3. Paste → Format
4. Default values:
   - **Type**: Deliverable
   - **Status**: 🔄 In Progress
5. **Quan trọng**: Thay `{{PHASE_NUM}}`, `{{PHASE_NAME}}` bằng phase thực tế khi dùng

---

## 🔗 Bước 5: Link GitHub Notes (Optional)

### Thêm property "GitHub Notes" vào database:
1. **Add a property** → **URL** → Name: `GitHub Notes`
2. Mỗi khi tạo daily page → Paste link:
   ```
   https://github.com/TomTheCattt/simplebank-rust/blob/main/learning_roadmap/phase01-foundation/notes.md
   ```

### Hoặc tạo button "Open Notes":
Trong template Daily Review → Thêm callout:
> **📝 Notes Location:** `learning_roadmap/phase01-foundation/notes.md` (local)  
> **🔗 GitHub:** [View on GitHub](https://github.com/TomTheCattt/simplebank-rust/tree/main/learning_roadmap/phase01-foundation)

---

## 📱 Bước 6: Setup Mobile Widget (iOS/Android)

### iOS - Notion Widget:
1. Màn hình chính → Giữ app Notion → **Edit Home Screen** → **+** → **Notion** → Chọn database **Rust Learning Log** → **Add Widget**
2. Widget hiển thị: Recent entries, Quick add

### Android - Notion Widget:
1. Giữ màn hình chính → **Widgets** → **Notion** → Kéo database **Rust Learning Log** ra

---

## 🔄 Workflow Hàng Ngày Trong Notion

### Sáng - Tạo Daily Entry:
1. Mở Notion → Database **Rust Learning Log**
2. Click **New** → Chọn template **📅 Daily Review Template**
3. Điền: Date (auto), Phase, Focus, Hours
4. Học xong → Mở page → Tick checkboxes, ghi chú

### Tối - Update:
1. Mở page hôm nay → Cập nhật Hours, Mood, What clicked/What's fuzzy
2. Copy nội dung quan trọng → Paste vào `notes.md` local (VS Code)
3. `git add notes.md` → `git commit` → `git push`

### Chủ Nhật - Weekly Review:
1. **New** → Chọn **📊 Weekly Review Template**
2. Điền reflection, update metrics
3. Mở **Rust Learning Log** → Filter: This Week → Review all daily entries
4. Update `progress_tracker.md` local → Commit push

---

## 📊 Bước 7: Tạo Dashboard View (Optional)

### View 1: "This Week" (Kanban)
1. Database → **Add view** → **Board** → Name: `This Week`
2. Group by: **Status**
3. Filter: **Date** → **This week**
4. Hide: Mood, GitHub Notes

### View 2: "Progress Tracker" (Calendar)
1. **Add view** → **Calendar** → Name: `Progress Calendar`
2. Date property: **Date**
3. Color by: **Phase**

### View 3: "Phase Overview" (Table)
1. **Add view** → **Table** → Name: `Phase Overview`
2. Group by: **Phase**
3. Sort: **Date** ▼
4. Show: Date, Type, Focus, Hours, Status

---

## 🎯 Quick Commands Notion

| Hành động | Shortcut |
|-----------|----------|
| Mở template nhanh | `Cmd/Ctrl + N` → Chọn template |
| Tìm page | `Cmd/Ctrl + P` → gõ tên |
| Duplicate page | `Cmd/Ctrl + D` |
| Toggle checkbox | Click hoặc `Space` |
| Link page | `[[` → gõ tên page |

---

## 🔧 Troubleshooting

| Vấn đề | Fix |
|--------|-----|
| Markdown table không render | Tạo Table - Inline mới trong Notion, copy data |
| Code block không highlight | Đảm bảo language tag: ````rust` |
| Template không hiện | Click mũi tên cạnh **New** → check template list |
| Mobile widget không cập nhật | Pull to refresh, hoặc re-add widget |

---

## 📁 Files Nguồn (Đã có sẵn)

| Template | File Path |
|----------|-----------|
| Daily Review | `learning_roadmap/templates/daily_review.md` |
| Weekly Review | `learning_roadmap/templates/weekly_review.md` |
| Phase Deliverable | `learning_roadmap/templates/phase_deliverable_checklist.md` |
| Notes Template | `learning_roadmap/templates/notes_template.md` |
| GitHub Project Board | `learning_roadmap/templates/github_project_board.md` |

---

## ✅ Checklist Setup Hoàn Tất

- [ ] Database "Rust Learning Log" created với 9 properties
- [ ] Template "📅 Daily Review Template" created từ daily_review.md
- [ ] Template "📊 Weekly Review Template" created từ weekly_review.md
- [ ] Template "🎯 Phase Deliverable Checklist" created
- [ ] Default values set cho mỗi template
- [ ] View "This Week" (Kanban) created
- [ ] View "Progress Calendar" created
- [ ] Mobile widget added (iOS/Android)
- [ ] Test: Tạo daily entry → fill → tick checkboxes → OK

---

**Done!** Bây giờ bạn có hệ thống tracking trong Notion sync với Git progress tracker. 🎉

**Workflow:** Notion (daily reflection) + Git (progress_tracker.md weekly) = Complete tracking system.
