# 📱 Multi-Device Learning Workflow

Hướng dẫn sync tiến độ học Rust trên nhiều thiết bị (MacBook, iMac, iPad, Windows...)

---

## 🎯 Nguyên tắc cốt lõi

| Nguyên tắc | Giải pháp |
|------------|-----------|
| **Single source of truth** | GitHub repo `rust-learning` (private) |
| **Offline-first** | Git works offline, push khi online |
| **Conflict-free** | Mỗi device làm phase riêng hoặc commit thường xuyên |
| **Progress visible** | GitHub Projects + `progress_tracker.md` |

---

## 🔧 Setup lần đầu (mỗi device mới)

### 1. Clone repo
```bash
# HTTPS (khuyên dùng - không cần SSH key)
git clone https://github.com/YOUR_USERNAME/rust-learning.git
cd rust-learning

# Hoặc SSH (nếu đã setup SSH key)
git clone git@github.com:YOUR_USERNAME/rust-learning.git
```

### 2. Verify learning_roadmap
```bash
ls learning_roadmap/
# Should see: phase01-foundation/  phase02-testing-io/  ...  quickstart.sh  references/  templates/
```

### 3. Test quickstart
```bash
cd learning_roadmap
./quickstart.sh 01
```

### 4. Setup Git identity (lần đầu trên device này)
```bash
git config user.name "Your Name"
git config user.email "your@email.com"

# Optional: cache credentials (macOS/Linux)
git config --global credential.helper cache
git config --global credential.helper 'cache --timeout=3600'  # 1 hour

# Windows
git config --global credential.helper manager-core
```

---

## 🔄 Daily Workflow (5 phút)

### Sáng - Bắt đầu học
```bash
# 1. Pull latest (tránh conflict)
cd ~/rust-learning
git pull origin main

# 2. Xem phase hiện tại
./learning_roadmap/quickstart.sh 01

# 3. Mở notes
code learning_roadmap/phase01-foundation/notes.md
```

### Trong ngày - Học & Ghi chép
```bash
# Mỗi 30-60 phút commit notes (không cần message đẹp)
git add learning_roadmap/phase01-foundation/notes.md
git commit -m "Phase 01: notes - Ch 9.2 error propagation"
git push origin main
```

### Tối - Kết thúc ngày
```bash
# 1. Commit final notes
git add learning_roadmap/phase01-foundation/notes.md
git commit -m "Phase 01: Day 2 complete - Ch 9.2, 9.3 done"
git push

# 2. Update progress tracker (optional, weekly enough)
git add learning_roadmap/references/progress_tracker.md
git commit -m "Progress: Week 1 - Phase 01 40% complete"
git push
```

---

## 📅 Weekly Workflow (Chủ Nhật - 30 phút)

```bash
# 1. Pull latest
git pull

# 2. Open weekly review template
code learning_roadmap/templates/weekly_review.md
# Copy content → new file in Obsidian/Notion OR edit directly in progress_tracker.md

# 3. Update progress_tracker.md
code learning_roadmap/references/progress_tracker.md
# - Tick checkboxes
# - Update self-assessment ratings
# - Add reflection notes

# 4. Create GitHub issues for next week (via web UI or gh)
# Go to GitHub Projects → "This Week" column → add issues

# 5. Commit & push
git add learning_roadmap/references/progress_tracker.md
git commit -m "Weekly review: Week 1 complete - Phase 01 60%"
git push
```

---

## 🔀 Multi-Device Scenarios

### Scenario A: MacBook (day) → iMac (evening)
```bash
# On MacBook (end of day)
git add -A
git commit -m "WIP: Phase 01 notes - Ch 9.3 custom errors"
git push

# On iMac (start evening)
git pull
# Continue editing notes.md
```

### Scenario B: iPad (reading only) → MacBook (coding)
- **iPad**: Read Rust Book offline (save PDF/EPUB), take photos of handwritten notes
- **MacBook**: Type notes, code exercises, commit

### Scenario C: Conflict (rare - same file edited on 2 devices)
```bash
# Git sẽ báo conflict khi pull
git pull
# Output: CONFLICT (content): Merge conflict in learning_roadmap/phase01-foundation/notes.md

# Fix:
code learning_roadmap/phase01-foundation/notes.md
# Giữ version tốt hơn, hoặc merge thủ công
git add learning_roadmap/phase01-foundation/notes.md
git commit -m "Resolve conflict: merge notes from both devices"
git push
```

**Tip**: Tránh conflict bằng cách:
- Commit thường xuyên (mỗi 30-60 phút)
- Mỗi device focus phase khác nhau nếu cùng lúc học
- Communication: "I'm working on Phase 01 notes now"

---

## 🌐 GitHub Web UI (Mobile/Tablet)

Không cần terminal - dùng GitHub web/app:

| Hành động | Cách làm trên web/app |
|-----------|----------------------|
| Xem progress_tracker.md | Repo → `learning_roadmap/references/progress_tracker.md` |
| Sửa notes nhanh | File → edit (pencil icon) → commit directly |
| Tạo issue cho tuần sau | Issues → New Issue → chọn milestone |
| Cập nhật Project board | Projects → drag & drop cards |
| Xem diff notes | Commits → click commit → view changes |

**GitHub Mobile App** (iOS/Android): Xem issues, Projects, notifications, review PR.

---

## 📦 Sync Strategy Comparison

| Cách | Ưu | Nhược | Khuyên dùng |
|------|-----|--------|-------------|
| **Git + GitHub (này)** | Free, offline, version history, PR review, CI | Cần Git basics | ✅ **Chuẩn** |
| Obsidian Sync | Rich notes, graph view, mobile app | $4-8/tháng, vendor lock-in | Nếu thích Obsidian |
| Notion | Rich UI, database, template | Không offline tốt, slow mobile | Nếu team/shared |
| Google Drive/Dropbox | Simple sync | No version control, conflict risk | ❌ Không khuyên |
| rsync/Unison | Fast, offline | Manual, no history UI | Power users only |

---

## 🛡️ Backup & Safety

### GitHub là backup chính
- Repo private → chỉ bạn xem
- Git history = unlimited undo
- GitHub có 99.99% uptime

### Local backup (optional)
```bash
# Weekly: backup toàn bộ folder ra external drive
rsync -av ~/rust-learning/ /Volumes/Backup/rust-learning-$(date +%Y%m%d)/

# Hoặc dùng Time Machine (macOS) / File History (Windows)
```

### Disaster recovery
```bash
# Mất laptop? Mua mới → cài Git → clone repo → continue
git clone https://github.com/YOUR_USERNAME/rust-learning.git
cd rust-learning
./learning_roadmap/quickstart.sh 01
```

---

## 🎯 Quick Commands Cheatsheet

```bash
# === DAILY ===
cd ~/rust-learning
git pull                              # Sync trước khi học
code learning_roadmap/phase01-foundation/notes.md  # Học & ghi chép
git add learning_roadmap/phase01-foundation/notes.md
git commit -m "Phase 01: Ch 9.2 ? operator"
git push

# === WEEKLY ===
git pull
code learning_roadmap/references/progress_tracker.md
git add learning_roadmap/references/progress_tracker.md
git commit -m "Week 1 review: Phase 01 70%"
git push

# === NEW DEVICE ===
git clone https://github.com/USER/rust-learning.git
cd rust-learning
./learning_roadmap/quickstart.sh 01

# === STATUS CHECK ===
git status                    # Xem file nào thay đổi
git log --oneline -10         # Xem commit gần đây
git diff learning_roadmap/phase01-foundation/notes.md  # Xem diff
```

---

## 🆘 Troubleshooting

| Vấn đề | Giải pháp |
|--------|-----------|
| `git push` rejected | `git pull --rebase` → fix conflict → `git push` |
| Forgot to pull trước khi edit | `git stash` → `git pull` → `git stash pop` |
| Commit sai message | `git commit --amend` (chỉ local) |
| Push lên nhầm branch | `git push origin main:main --force-with-lease` (cẩn thận!) |
| Mất internet | `git commit` local → `git push` khi có net |
| File quá lớn (>100MB) | Git LFS hoặc xóa file, dùng `.gitignore` |

---

## 📱 Mobile-Friendly Tips

1. **GitHub Mobile App**: Cài đặt, bật notification cho repo
2. **Save Rust Book offline**: Download EPUB/PDF từ rust-book-vn-main
3. **Voice notes**: Dùng iOS Voice Memos / Android Recorder ghi ý tưởng khi đi lại
4. **Photos**: Chụp whiteboard/paper notes → upload GitHub issue attachment
5. **Reading mode**: GitHub web có "Raw" view cho .md files dễ đọc trên mobile

---

## ✅ Checklist Setup Hoàn Tất

- [ ] GitHub repo `rust-learning` created (private)
- [ ] Local clone trên device chính
- [ ] `quickstart.sh 01` chạy OK
- [ ] Git identity config trên tất cả devices
- [ ] GitHub Project board created (nếu dùng gh CLI)
- [ ] Phase 01 issues created
- [ ] Daily workflow tested (commit → push → pull trên device khác)
- [ ] Weekly review template setup trong Obsidian/Notion
- [ ] Backup strategy defined

---

**Ready to learn!** 🦀 Chỉ cần `git pull` → học → `git commit` → `git push` mỗi ngày.
