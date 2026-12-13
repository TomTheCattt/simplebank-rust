# 📊 Progress Tracker

Update file này mỗi tuần. Khi hoàn thành phase → đổi `⬜` thành `✅`

---

## Phase Completion Status

| Phase | Status | Start Date | End Date | Deliverable | Notes |
|-------|--------|------------|----------|-------------|-------|
| 01 Foundation | ⬜ | | | `bank-error` crate | |
| 02 Testing & I/O | ⬜ | | | `bank-cli` tool | |
| 03 Functional | ⬜ | | | Refactored crates | |
| 04 Smart Pointers | ⬜ | | | `bank-threadpool` | |
| 05 Async | ⬜ | | | `bank-async` server | |
| 06 Web Server | ⬜ | | | `bank-axum` API | |
| 07 SimpleBank HTTP | ⬜ | | | Full REST API | |
| 08 gRPC + Prod | ⬜ | | | Production stack | |

---

## Detailed Checklist

### Phase 01: Foundation (Ch 9-10)
- [ ] Ch 9.1: panic! vs Result
- [ ] Ch 9.2: Result, ?, error propagation
- [ ] Ch 9.3: Custom error (thiserror)
- [ ] Ch 9.4: anyhow for apps
- [ ] Ch 10.1: Generics syntax
- [ ] Ch 10.2: Traits - define, implement, default
- [ ] Ch 10.2: Trait objects (dyn Trait)
- [ ] Ch 10.3: Lifetimes syntax & elision
- [ ] Ch 10.3: Lifetime bounds, 'static
- [ ] **Deliverable**: `bank-error` crate build/test/doc pass
- [ ] **Notes**: `phase01-foundation/notes.md` completed
- [ ] **Review**: Explain "Why Result over exceptions?" to peer

### Phase 02: Testing & I/O (Ch 11-12)
- [ ] Ch 11.1: Unit tests, assert macros
- [ ] Ch 11.2: Integration tests
- [ ] Ch 11.3: Test organization
- [ ] Ch 12.1: CLI args (clap)
- [ ] Ch 12.2: File I/O
- [ ] Ch 12.3: Error handling in I/O
- [ ] Ch 12.4: Testing library functionality
- [ ] Ch 12.5: Environment variables
- [ ] Ch 12.6: stderr vs stdout
- [ ] **Deliverable**: `bank-cli` tool working
- [ ] **Notes**: `phase02-testing-io/notes.md` completed

### Phase 03: Functional (Ch 13)
- [ ] Ch 13.1: Closures, capture modes
- [ ] Ch 13.1: Fn, FnMut, FnOnce traits
- [ ] Ch 13.2: Iterator trait, adapters, consumers
- [ ] Ch 13.3: Improving I/O project with iterators
- [ ] Ch 13.4: Performance, zero-cost abstraction
- [ ] **Deliverable**: Refactored crates with functional style
- [ ] **Notes**: `phase03-functional/notes.md` completed

### Phase 04: Smart Pointers & Concurrency (Ch 15-16)
- [ ] Ch 15.1: Box - heap, recursive types
- [ ] Ch 15.2: Deref, DerefMut
- [ ] Ch 15.3: Drop trait, RAII
- [ ] Ch 15.4: Rc - reference counting
- [ ] Ch 15.5: RefCell - interior mutability
- [ ] Ch 15.6: Reference cycles, Weak
- [ ] Ch 16.1: Threads, spawn, join
- [ ] Ch 16.2: Message passing, channels
- [ ] Ch 16.3: Shared state, Mutex, Arc
- [ ] Ch 16.4: Send, Sync traits
- [ ] **Deliverable**: `bank-threadpool` crate production-ready
- [ ] **Notes**: `phase04-smart-pointers-concurrency/notes.md` completed

### Phase 05: Async (Ch 17 + Async Book)
- [ ] Ch 17.1: async fn, Future trait
- [ ] Ch 17.1: poll, Context, Waker
- [ ] Ch 17.2: Pin, Unpin
- [ ] Ch 17.2: Future combinators (join, select)
- [ ] Ch 17.3: Streams
- [ ] Ch 17.4: Async patterns
- [ ] Tokio: Runtime, tasks, sync primitives
- [ ] Tokio: Channels, time, IO
- [ ] Cancellation safety
- [ ] Structured concurrency (JoinSet)
- [ ] **Deliverable**: `bank-async` TCP server/client
- [ ] **Notes**: `phase05-async/notes.md` completed

### Phase 06: Web Server (Ch 21 + Axum)
- [ ] Ch 21.1: Single-threaded HTTP server
- [ ] Ch 21.2: Multi-threaded with thread pool
- [ ] Ch 21.3: Graceful shutdown
- [ ] Axum: Router, handlers, extractors
- [ ] Axum: State, Extension, middleware
- [ ] Axum: Error handling, responses
- [ ] SQLx: Queries, migrations, transactions
- [ ] Auth: JWT, Argon2, middleware
- [ ] Observability: tracing, metrics
- [ ] Docker: Multi-stage build
- [ ] **Deliverable**: `bank-axum` production REST API
- [ ] **Notes**: `phase06-web-server/notes.md` completed

### Phase 07: SimpleBank HTTP (Port from Go)
- [ ] Workspace setup + config
- [ ] Database migrations (copy from Go)
- [ ] Domain models + SQLx FromRow
- [ ] Repository traits + implementations
- [ ] Store/Transaction orchestration
- [ ] Service layer business logic
- [ ] Auth: JWT + middleware
- [ ] HTTP handlers for all endpoints
- [ ] Integration tests (sqlx::test)
- [ ] Docker compose + CI/CD
- [ ] **Deliverable**: Full SimpleBank REST API
- [ ] **Notes**: `phase07-simplebank-http/notes.md` completed

### Phase 08: gRPC + Production
- [ ] Protobuf + tonic-build
- [ ] gRPC server implementation
- [ ] gRPC client usage
- [ ] Interceptors (auth, logging, metrics)
- [ ] Streaming (server/client/bidi)
- [ ] All SimpleBank gRPC services
- [ ] TLS/mTLS
- [ ] Health checking, reflection
- [ ] Observability: OpenTelemetry, Jaeger
- [ ] Kubernetes manifests
- [ ] CI/CD pipeline
- [ ] Load testing, chaos testing
- [ ] **Deliverable**: Production-ready gRPC + HTTP stack
- [ ] **Notes**: `phase08-grpc-production/notes.md` completed

---

## Knowledge Self-Assessment

Rate 1-5 (1=clueless, 5=can teach others)

| Concept | Current | Target | Date Achieved |
|---------|---------|--------|---------------|
| Ownership/Borrowing | | 5 | |
| Error Handling (Result, ?) | | 5 | |
| Generics | | 4 | |
| Traits (define, impl, dyn) | | 4 | |
| Lifetimes | | 4 | |
| Smart Pointers (Box/Rc/Arc) | | 4 | |
| Interior Mutability (RefCell/Mutex) | | 4 | |
| Concurrency (threads, channels) | | 4 | |
| Send/Sync | | 4 | |
| Async/Await | | 4 | |
| Future/Pin/Waker | | 3 | |
| Tokio Runtime | | 4 | |
| Streams | | 3 | |
| HTTP (Axum) | | 4 | |
| SQLx | | 4 | |
| JWT/Auth | | 4 | |
| Testing | | 4 | |
| gRPC (Tonic) | | 3 | |
| Observability | | 3 | |
| Docker/K8s | | 3 | |

---

## Weekly Metrics

| Week | Hours | Chapters Done | Crates Built | Lines Code | Tests | Blockers |
|------|-------|---------------|--------------|------------|-------|----------|
| 1 | | | | | | |
| 2 | | | | | | |
| 3 | | | | | | |
| ... | | | | | | |

---

## Reflection Log

### Month 1 Reflection
**What worked:**
- 

**What didn't:**
- 

**Adjustments for Month 2:**
- 

### Month 2 Reflection
**What worked:**
- 

**What didn't:**
- 

**Adjustments for Month 3:**
- 

(Continue for each month...)

---

## Resources Completed

- [ ] Rust Book VN (Ch 1-21)
- [ ] Rust Book EN (reference)
- [ ] Rust by Example (key sections)
- [ ] Async Book (all chapters)
- [ ] Tokio Tutorial (all)
- [ ] SQLx Docs (patterns used)
- [ ] Axum Guide (all examples)
- [ ] Tonic Tutorial (all)
- [ ] techschool/simplebank (Go code reviewed)
- [ ] SimpleBank Rust (port completed)
