# Phase {{PHASE_NUM}} Deliverable Checklist

> Copy vào folder phase, rename thành `DELIVERABLE_CHECKLIST.md`, track progress.

---

## Phase {{PHASE_NUM}}: {{PHASE_NAME}}
**Target Weeks:** {{START_WEEK}} - {{END_WEEK}}
**Rust Book Chapters:** {{CHAPTERS}}

---

## 📚 Learning Objectives (Must Master)

- [ ] Objective 1
- [ ] Objective 2
- [ ] Objective 3
- [ ] Objective 4
- [ ] Objective 5

---

## 💻 Required Exercises (From Book + Custom)

| Exercise | Source | Status | Notes |
|----------|--------|--------|-------|
| Exercise 1 | Ch X.Y | ⬜/✅ | |
| Exercise 2 | Ch X.Y | ⬜/✅ | |
| Exercise 3 | Custom | ⬜/✅ | |

---

## 🎯 Deliverable: {{DELIVERABLE_NAME}}

**Repo:** `{{CRATE_NAME}}` (library / binary)
**Path:** `/Users/tomthecat/simplebank-rust/learning_roadmap/phase{{PHASE_NUM}}-.../{{CRATE_NAME}}/`

### Requirements Checklist

#### Core Functionality
- [ ] Requirement 1
- [ ] Requirement 2
- [ ] Requirement 3

#### Code Quality
- [ ] `cargo build --release` - no warnings
- [ ] `cargo test` - all pass, coverage > 80%
- [ ] `cargo clippy` - no warnings
- [ ] `cargo fmt` - formatted
- [ ] `cargo doc --no-deps` - docs generated

#### Architecture
- [ ] Proper module structure
- [ ] Traits for abstraction (where needed)
- [ ] Error handling with `thiserror`/`anyhow`
- [ ] Config via `config` crate (if applicable)
- [ ] Logging with `tracing` (if applicable)

#### Documentation
- [ ] README với usage examples
- [ ] Module-level docs (`//!`)
- [ ] Public API docs (`///`)
- [ ] Examples in `examples/` folder

#### Testing
- [ ] Unit tests (logic only)
- [ ] Integration tests (if binary)
- [ ] Property-based tests (if applicable)
- [ ] Benchmarks (if performance critical)

---

## 🔗 SimpleBank Mapping Verification

| Go Component | Rust Implementation | Verified |
|--------------|---------------------|----------|
|              |                     | ⬜       |
|              |                     | ⬜       |

---

## 📝 Knowledge Verification (Can You Explain?)

- [ ] Concept 1: Explain to 5-year-old
- [ ] Concept 2: Explain to peer
- [ ] Concept 3: Write blog post
- [ ] Concept 4: Answer StackOverflow-style question

---

## 📅 Timeline Tracking

| Week | Planned | Actual | Delta | Notes |
|------|---------|--------|-------|-------|
| {{START_WEEK}} | | | | |
| {{START_WEEK+1}} | | | | |
| ... | | | | |
| {{END_WEEK}} | | | | |

---

## ✅ Phase Complete Criteria

- [ ] All learning objectives mastered (self-rate 4/5+)
- [ ] Deliverable builds, tests, docs pass
- [ ] Notes.md completed with deep-dive answers
- [ ] Weekly reflections done for each week
- [ ] Progress tracker updated
- [ ] Ready to explain phase concepts to others
- [ ] Next phase prerequisites met

---

## 🚀 Next Phase Prep

- [ ] Read next phase README
- [ ] Identify prerequisite concepts
- [ ] Set up next deliverable repo structure
- [ ] Schedule week 1 tasks
