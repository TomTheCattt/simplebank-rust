# 🦀 Rust Learning Roadmap: Từ Chương 8 → Backend/System Engineer

**Target**: 6-9 tháng | **Phương pháp**: Deep-dive + Project-driven | **Goal**: Tự tin triển khai production backend

---

## 📍 Vị trí hiện tại
- ✅ Đã học: Chương 1-8 (Variables, Ownership, Structs, Enums, Modules, Collections)
- 📍 Đang ở: Chương 8 (Vectors, Strings, Hash Maps)
- 🎯 Mục tiêu: Hiểu sâu **Chương 9-21** + Async ecosystem + Production patterns

---

## 🗓️ Timeline Overview (26-39 tuần)

| Phase | Tuần | Rust Book | Chủ đề cốt lõi | Deliverable |
|-------|------|-----------|----------------|-------------|
| **01** | 1-3 | Ch 9-10 | Error Handling, Generics, Traits, Lifetimes | Mini library crate |
| **02** | 4-5 | Ch 11-12 | Testing, I/O, CLI Project | CLI tool (grep-like) |
| **03** | 6-7 | Ch 13 | Closures, Iterators, Functional patterns | Refactor CLI + Iterator adapters |
| **04** | 8-10 | Ch 15-16 | Smart Pointers, Concurrency, Sync/Send | Thread pool + Shared state demo |
| **05** | 11-14 | Ch 17 | Async/Await, Futures, Tokio, Streams | Mini async runtime + TCP echo |
| **06** | 15-18 | Ch 21 | Web Server từ zero → Axum | HTTP server + middleware |
| **07** | 19-26 | - | **SimpleBank HTTP** (port từ Go) | Full REST API + SQLx + JWT |
| **08** | 27-34 | - | **SimpleBank gRPC** + Production | gRPC, Tonic, Observability, Deploy |

---

## 🎯 Nguyên tắc học tập (QUAN TRỌNG)

### 1. **Hiểu gốc - không chỉ dùng**
- Mọi `?`, `.await`, `Arc<Mutex<T>>`, `Box<dyn Trait>` → biết **tại sao**, **cách hoạt động**, **trade-off**
- Đọc source code của std library & crate phổ biến (tokio, axum, sqlx, tonic)

### 2. **Viết code mỗi ngày** (tối thiểu 1-2h)
- Không chỉ đọc sách → phải gõ code, break code, fix code
- Mỗi phase có **bài tập bắt buộc** + **bài tập mở rộng**

### 3. **Project-driven learning**
- Học Ch 9 khi cần handle error trong project
- Học Ch 10 khi cần abstraction trong project
- Học Ch 17 khi cần async trong project
- **Không học lý thuyết izolated**

### 4. **Documentation-driven**
- Mọi phase ghi chú vào `learning_roadmap/phaseXX/notes.md`
- Tạo cheatsheet cá nhân cho từng khái niệm khó

### 5. **Review tuần** (30 phút cuối tuần)
- Đọc lại notes
- Giải thích to cho "người không biết Rust" (Feynman technique)
- Cập nhật roadmap nếu cần

---

## 📚 Nguồn tài liệu chính

| Nguồn | Đường dẫn | Dùng cho |
|-------|-----------|----------|
| **Rust Book VN** | `/Users/tomthecat/Downloads/Code/rust-book-vn-main/src-vi/` | Lý thuyết chính |
| **Rust Book EN** | https://doc.rust-lang.org/book/ | Tra cứu thuật ngữ gốc |
| **Rust by Example** | https://doc.rust-lang.org/rust-by-example/ | Code samples |
| **Async Book** | https://rust-lang.github.io/async-book/ | Async deep-dive |
| **Tokio Tutorial** | https://tokio.rs/tokio/tutorial | Async runtime |
| **SQLx Docs** | https://docs.rs/sqlx/latest/sqlx/ | Database |
| **Tonic gRPC** | https://docs.rs/tonic/latest/tonic/ | gRPC |
| **Axum Guide** | https://docs.rs/axum/latest/axum/ | Web framework |

---

## ✅ Checklist trước khi bắt đầu Phase 1

- [ ] Đã cài `rustup`, `cargo`, `rust-analyzer` (VS Code)
- [ ] Biết chạy `cargo new`, `cargo build`, `cargo test`, `cargo doc`
- [ ] Hiểu `Vec<T>`, `String`, `HashMap<K,V>` (Ch 8) - **Ôn lại nếu gãy**
- [ ] Biết `mod`, `use`, `pub`, file structure (Ch 7)
- [ ] Có PostgreSQL local hoặc Docker (`docker run postgres:16`)
- [ ] Clone `techschool/simplebank` để tham chiếu: `git clone https://github.com/techschool/simplebank`

---

## 🚀 Bắt đầu

```bash
cd /Users/tomthecat/simplebank-rust/learning_roadmap
cat phase01-foundation/README.md   # Đọc phase đầu tiên
```

---

## 📊 Progress Tracking

| Phase | Status | Start Date | End Date | Notes |
|-------|--------|------------|----------|-------|
| 01 Foundation | ⬜ Not Started | | | |
| 02 Testing & I/O | ⬜ Not Started | | | |
| 03 Functional | ⬜ Not Started | | | |
| 04 Smart Pointers | ⬜ Not Started | | | |
| 05 Async | ⬜ Not Started | | | |
| 06 Web Server | ⬜ Not Started | | | |
| 07 SimpleBank HTTP | ⬜ Not Started | | | |
| 08 gRPC + Prod | ⬜ Not Started | | | |

> **Tip**: Cập nhật file này mỗi tuần. Khi hoàn thành phase → đổi `⬜` thành `✅`
