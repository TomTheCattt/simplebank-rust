# 📖 Manual GitHub Setup (Không cần gh CLI)

Nếu không cài được `gh` CLI, làm theo hướng dẫn này trên trình duyệt web.

---

## 1. Tạo GitHub Repository

1. Mở: **https://github.com/new**
2. Điền:
   - **Repository name**: `rust-learning` (hoặc tên bạn thích)
   - **Description**: `Rust learning roadmap + SimpleBank project (6-9 months)`
   - **Visibility**: ✅ **Private** (khuyên dùng cho learning)
   - **KHÔNG tick**: Add README, .gitignore, License
3. Click **"Create repository"**

---

## 2. Kết nối Local Repo với GitHub

Sau khi tạo repo, GitHub sẽ hiện trang hướng dẫn. Chạy lệnh này:

```bash
cd /Users/tomthecat/simplebank-rust

# Thay YOUR_USERNAME bằng GitHub username của bạn
git remote add origin https://github.com/YOUR_USERNAME/rust-learning.git

# Rename branch to main (GitHub default)
git branch -M main

# Push lần đầu
git push -u origin main
```

**Lưu ý**: Lần đầu push sẽ hỏi username/password.
- **Username**: GitHub username
- **Password**: **Personal Access Token (PAT)** - KHÔNG dùng password đăng nhập

### Tạo Personal Access Token (PAT):
1. GitHub → Settings (góc trên phải) → Developer settings → Personal access tokens → **Tokens (classic)**
2. **Generate new token (classic)**
3. Name: `rust-learning-cli`
4. Expiration: 90 days (hoặc No expiration)
5. Scopes tick: ✅ `repo` (full control of private repos)
6. **Generate token** → **COPY NGAY** (chỉ hiện 1 lần!)
7. Dùng token này làm password khi `git push`

---

## 3. Setup GitHub Project Board (Web UI)

### Tạo Project:
1. Vào repo `rust-learning` → tab **Projects** → **New project**
2. **Create project** → **Board** (kanban)
3. Name: `Rust Learning Roadmap`
4. **Create project**

### Tạo Columns:
Click **"+"** thêm columns theo thứ tự:
1. 📚 **Backlog**
2. 🎯 **This Week**
3. 🔄 **In Progress**
4. 👀 **Code Review**
4. ✅ **Done**
5. 📦 **Archive**

### Tạo Custom Fields:
Trong project → **⋮** (3 chấm) → **Settings** → **Fields** → **New field**:

| Field Name | Type | Options |
|------------|------|---------|
| **Phase** | Single select | Phase 01: Foundation, Phase 02: Testing & I/O, Phase 03: Functional, Phase 04: Smart Pointers, Phase 05: Async, Phase 06: Web Server, Phase 07: SimpleBank HTTP, Phase 08: gRPC + Production |
| **Status** | Single select | 📚 Backlog, 🎯 This Week, 🔄 In Progress, 👀 Code Review, ✅ Done |
| **Week** | Number | (để nhập số tuần) |

### Tạo Milestones:
Repo → **Issues** → **Milestones** → **New milestone**:

| Title | Due Date | Description |
|-------|----------|-------------|
| Phase 01: Foundation | +3 weeks | Ch 9-10: Error, Generics, Traits, Lifetimes |
| Phase 02: Testing & I/O | +5 weeks | Ch 11-12: Testing, CLI Project |
| Phase 03: Functional | +7 weeks | Ch 13: Closures, Iterators |
| Phase 04: Smart Pointers | +10 weeks | Ch 15-16: Box/Rc/Arc, Threads |
| Phase 05: Async | +14 weeks | Ch 17 + Async Book |
| Phase 06: Web Server | +18 weeks | Ch 21 + Axum |
| Phase 07: SimpleBank HTTP | +26 weeks | Full port from Go |
| Phase 08: gRPC + Production | +34 weeks | Tonic, Observability, K8s |

---

## 4. Tạo Issues cho Phase 01

Repo → **Issues** → **New issue** → Tạo từng issue sau:

### Issues Learning (tick milestone "Phase 01: Foundation", label `phase-01`, `learning`):

1. **Ch 9.1: panic! vs Result - Read & Examples**
2. **Ch 9.2: Result, ?, error propagation - Exercises**
3. **Ch 9.3: Custom error type with thiserror**
4. **Ch 9.4: anyhow for application errors**
5. **Ch 10.1: Generics syntax, Option<T>, Result<T,E>**
6. **Ch 10.2: Traits - define, implement, default**
7. **Ch 10.2: Trait objects (dyn Trait) vs impl Trait**
8. **Ch 10.3: Lifetimes syntax & elision rules**

### Issue Deliverable (tick milestone "Phase 01: Foundation", label `phase-01`, `deliverable`):

**Title**: `Deliverable: Create bank-error crate`

**Body**:
```markdown
## Requirements
- [ ] `AppError` enum: NotFound, Validation, Database, Internal, Unauthorized
- [ ] `From<sqlx::Error>` implementation
- [ ] `ErrorContext` trait with `.context("msg")` like anyhow
- [ ] 100% test coverage for error conversion
- [ ] `cargo doc --no-deps` pass

## Acceptance Criteria
- [ ] `cargo build --release` no warnings
- [ ] `cargo test` all pass
- [ ] `cargo clippy` clean
- [ ] Documentation generated
```

---

## 5. Setup GitHub Actions (Optional - CI cho deliverables)

Repo → **Actions** → **New workflow** → **set up a workflow yourself** → Paste:

```yaml
# .github/workflows/learning-check.yml
name: Learning Check

on:
  push:
    paths:
      - 'learning_roadmap/phase01-foundation/**'
      - 'learning_roadmap/phase02-testing-io/**'
      # Add more phases as you go

jobs:
  check-phase:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      
      - name: Install Rust
        uses: dtolnay/rust-toolchain@stable
        with:
          components: rustfmt, clippy
      
      - name: Cache cargo
        uses: Swatinem/rust-cache@v2
      
      - name: Check fmt
        run: cargo fmt --all -- --check
      
      - name: Check clippy
        run: cargo clippy --all-targets --all-features -- -D warnings
      
      - name: Check build
        run: cargo check --all-targets
      
      - name: Run tests
        run: cargo test --all
```

Click **Commit changes** → Tạo file `.github/workflows/learning-check.yml`

---

## 6. Mobile/Web Daily Usage

### GitHub Mobile App (iOS/Android):
1. Cài app **GitHub** từ App Store/Play Store
2. Đăng nhập
3. Vào repo `rust-learning`
4. Bật **Notifications** cho repo này
5. Dùng để:
   - Xem issuesassigned cho tuần
   - Cập nhật Project board (drag & drop)
   - Đọc `progress_tracker.md` (Repo → Code → learning_roadmap/references/)
   - Review commit history

### Trên trình duyệt web (iPad/tablet):
- **GitHub.dev**: Nhấn `.` (chấm) trên repo → mở VS Code web
- Chỉnh sửa `notes.md` trực tiếp → Commit
- Xem diff, history

---

## 7. Git Credential Helper (Lưu password/PAT)

### macOS:
```bash
git config --global credential.helper osxkeychain
# Lần đầu push sẽ lưu PAT vào Keychain
```

### Windows:
```bash
git config --global credential.helper manager-core
# Git Credential Manager sẽ hiện popup login
```

### Linux:
```bash
git config --global credential.helper libsecret
# Hoặc cache: git config --global credential.helper 'cache --timeout=3600'
```

---

## 8. Verify Setup Hoàn Tất

```bash
cd /Users/tomthecat/simplebank-rust

# 1. Check remote
git remote -v
# origin  https://github.com/YOUR_USERNAME/rust-learning.git (fetch)
# origin  https://github.com/YOUR_USERNAME/rust-learning.git (push)

# 2. Check branch
git branch
# * main

# 3. Test push/pull
git pull origin main
echo "test" >> test_sync.txt
git add test_sync.txt
git commit -m "Test sync"
git push origin main
git rm test_sync.txt
git commit -m "Cleanup test"
git push origin main

# 4. Open GitHub web
open https://github.com/YOUR_USERNAME/rust-learning
# Hoặc: xdg-open (Linux), start (Windows)
```

---

## ✅ Checklist Manual Setup

- [ ] GitHub repo `rust-learning` created (Private)
- [ ] PAT created với scope `repo`
- [ ] Local repo connected: `git remote add origin ...`
- [ ] First push successful: `git push -u origin main`
- [ ] GitHub Project board created with columns
- [ ] Custom fields: Phase, Status, Week
- [ ] 8 Milestones created
- [ ] Phase 01 issues created (8 learning + 1 deliverable)
- [ ] GitHub Actions workflow added (optional)
- [ ] Git credential helper configured
- [ ] Mobile app installed & notifications on
- [ ] Test sync: commit → push → pull works

---

## 🆘 Common Issues

| Issue | Fix |
|-------|-----|
| `remote origin already exists` | `git remote remove origin` → add lại |
| `Authentication failed` | Check PAT đúng, chưa hết hạn, scope `repo` |
| `Permission denied (publickey)` | Dùng HTTPS + PAT thay vì SSH |
| `rejected - non-fast-forward` | `git pull --rebase` → fix conflict → push |
| `Large file > 100MB` | `git rm --cached file` → add to `.gitignore` |

---

**Done!** Bây giờ bạn có thể sync tiến độ học giữa mọi thiết bị qua GitHub. 🎉
