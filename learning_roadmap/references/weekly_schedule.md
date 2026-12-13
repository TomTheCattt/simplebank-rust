# 📅 Weekly Schedule Template

Copy this vào Notion/Obsidian/Markdown file của bạn để track hàng tuần.

---

## Week Template

### Week X (Ngày X - Ngày Y): [Phase Name - Topic]

**Goals:**
- [ ] Goal 1
- [ ] Goal 2
- [ ] Goal 3

**Daily Log:**

| Day | Date | Hours | Activity | Notes/Blockers |
|-----|------|-------|----------|----------------|
| Mon |      |       |          |                |
| Tue |      |       |          |                |
| Wed |      |       |          |                |
| Thu |      |       |          |                |
| Fri |      |       |          |                |
| Sat |      |       |          |                |
| Sun |      |       | Review   |                |

**Deep-dive Questions Answered:**
1. Q: ... A: ...
2. Q: ... A: ...

**Code Written:**
- File/crate: ...
- Lines: ...
- Tests: ...

**Weekly Review (Sunday 30min):**
- What clicked?
- What still fuzzy?
- Adjust next week?
- Update roadmap?

---

## 39-Week Overview (9 months)

### Month 1: Foundation (Phase 1)
| Week | Dates | Focus | Deliverable |
|------|-------|-------|-------------|
| 1 | | Ch 9: Error Handling | `bank-error` crate |
| 2 | | Ch 10: Generics/Traits | `bank-core` traits |
| 3 | | Ch 10: Lifetimes + Review | Cheatsheet + Blog |

### Month 2: Testing & I/O (Phase 2)
| Week | Dates | Focus | Deliverable |
|------|-------|-------|-------------|
| 4 | | Ch 11: Testing | Unit + Integration tests |
| 5 | | Ch 12: CLI Project | `bank-cli` tool |

### Month 3: Functional (Phase 3)
| Week | Dates | Focus | Deliverable |
|------|-------|-------|-------------|
| 6 | | Ch 13: Closures | Refactor with closures |
| 7 | | Ch 13: Iterators | Custom iterators + bench |

### Month 4: Smart Pointers & Concurrency (Phase 4)
| Week | Dates | Focus | Deliverable |
|------|-------|-------|-------------|
| 8 | | Ch 15: Box, Rc, RefCell | Smart pointer mastery |
| 9 | | Ch 15: Arc, Weak + Ch 16: Threads | Thread safety |
| 10 | | Thread Pool Project | `bank-threadpool` crate |

### Month 5: Async (Phase 5)
| Week | Dates | Focus | Deliverable |
|------|-------|-------|-------------|
| 11 | | Ch 17: Future, Pin, Waker | Manual Future impl |
| 12 | | Tokio: Runtime, Sync, IO | TCP echo server |
| 13 | | Streams, Cancellation | Stream processing |
| 14 | | Async Project | `bank-async` server |

### Month 6: Web Server (Phase 6)
| Week | Dates | Focus | Deliverable |
|------|-------|-------|-------------|
| 15 | | Ch 21: HTTP from scratch | `bank-http-core` |
| 16 | | Axum: Router, Extractors, Middleware | CRUD endpoints |
| 17 | | SQLx, Auth, JWT | Full auth flow |
| 18 | | Production hardening | `bank-axum` API |

### Month 7-8: SimpleBank HTTP (Phase 7)
| Week | Dates | Focus | Deliverable |
|------|-------|-------|-------------|
| 19-20 | | Workspace setup, Domain, DB | Compile + migrate |
| 21-22 | | Repository Layer | All repos + traits |
| 23-24 | | Service Layer | Business logic + TX |
| 25 | | Auth Middleware | JWT + Protected routes |
| 26 | | API Handlers + Tests | Full REST API |

### Month 9: gRPC + Production (Phase 8)
| Week | Dates | Focus | Deliverable |
|------|-------|-------|-------------|
| 27-28 | | Tonic gRPC basics | Proto + Server/Client |
| 29-30 | | SimpleBank gRPC Services | All services ported |
| 31-32 | | Advanced: TLS, LB, Health | Production gRPC |
| 33-34 | | Observability, K8s, CI/CD | Production ready |

---

## Daily Minimum (Non-negotiable)

- [ ] **1h** đọc sách + gõ code theo ví dụ
- [ ] **30min** bài tập/hands-on
- [ ] **15min** ghi notes vào `notes.md`
- [ ] **15min** review hôm trước

## Weekly Must-Do

- [ ] Hoàn thành deliverable của tuần
- [ ] Cập nhật `progress_tracker.md`
- [ ] Viết 1 blog post / giải thích concept cho người khác
- [ ] Commit code lên GitHub (private repo OK)

## Monthly Review (Cuối tháng)

- [ ] Đọc lại tất cả notes tháng
- [ ] Tạo mindmap/concept map
- [ ] Identify gaps → adjust next month
- [ ] Celebrate progress! 🎉

---

## Time Boxing Tips

| Task | Max Time | If Stuck |
|------|----------|----------|
| Reading chapter | 2h | Skip, quay lại sau |
| Exercise | 1h | Xem solution, hiểu, xoá, làm lại |
| Debug compile error | 30min | `rust-analyzer` hint, search error |
| Deep-dive question | 45min | Ghi note, hỏi community, move on |
| Write notes | 20min | Bullet points OK, refine later |

---

## Energy Management

- **Morning (fresh)**: New concepts, hard chapters
- **Afternoon**: Coding, exercises, refactoring
- **Evening (light)**: Notes, review, planning
- **Weekend**: Buffer, project work, rest

**Rule**: Nếu 3 ngày liên tục không progress → giảm scope, không quit.
