#!/bin/bash
# Quick Start Script for Rust Learning Roadmap
# Usage: ./quickstart.sh [phase_number]

set -e

ROADMAP_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PHASE_NUM="${1:-01}"

# Colors
GREEN='\033[0;32m'
BLUE='\033[0;34m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
NC='\033[0m' # No Color

echo -e "${BLUE}╔══════════════════════════════════════════════════════════════╗${NC}"
echo -e "${BLUE}║     🦀 Rust Learning Roadmap - Quick Start                  ║${NC}"
echo -e "${BLUE}╚══════════════════════════════════════════════════════════════╝${NC}"
echo ""

# Validate phase
if [[ ! "$PHASE_NUM" =~ ^(0[1-8]|[1-8])$ ]]; then
    echo -e "${RED}Error: Phase must be 01-08${NC}"
    exit 1
fi

# Pad with zero
PHASE_NUM=$(printf "%02d" "$PHASE_NUM")

PHASE_DIRS=(
    "phase01-foundation"
    "phase02-testing-io"
    "phase03-functional"
    "phase04-smart-pointers-concurrency"
    "phase05-async"
    "phase06-web-server"
    "phase07-simplebank-http"
    "phase08-grpc-production"
)

PHASE_NAMES=(
    "Foundation: Error Handling, Generics, Traits, Lifetimes (Ch 9-10)"
    "Testing & I/O: Unit/Integration Tests, CLI Project (Ch 11-12)"
    "Functional: Closures, Iterators (Ch 13)"
    "Smart Pointers & Concurrency: Box/Rc/Arc, Threads (Ch 15-16)"
    "Async/Await: Future, Pin, Tokio, Streams (Ch 17 + Async Book)"
    "Web Server: HTTP from Zero to Axum (Ch 21 + Axum Guide)"
    "SimpleBank HTTP: Full Port from Go Project"
    "gRPC + Production: Tonic, Observability, K8s, CI/CD"
)

PHASE_DIR="${PHASE_DIRS[$((10#$PHASE_NUM - 1))]}"
PHASE_NAME="${PHASE_NAMES[$((10#$PHASE_NUM - 1))]}"

if [[ ! -d "$ROADMAP_DIR/$PHASE_DIR" ]]; then
    echo -e "${RED}Error: Phase directory not found: $PHASE_DIR${NC}"
    exit 1
fi

echo -e "${GREEN}📍 Phase $PHASE_NUM: $PHASE_NAME${NC}"
echo -e "${BLUE}📁 Directory: $ROADMAP_DIR/$PHASE_DIR${NC}"
echo ""

# Show README
echo -e "${YELLOW}📖 Phase README:${NC}"
echo "----------------------------------------"
head -80 "$ROADMAP_DIR/$PHASE_DIR/README.md"
echo "----------------------------------------"
echo ""

# Check notes.md
if [[ -f "$ROADMAP_DIR/$PHASE_DIR/notes.md" ]]; then
    echo -e "${GREEN}✅ Notes template ready: $PHASE_DIR/notes.md${NC}"
else
    echo -e "${YELLOW}⚠️  Notes template missing, copying...${NC}"
    cp "$ROADMAP_DIR/templates/notes_template.md" "$ROADMAP_DIR/$PHASE_DIR/notes.md"
fi

# Show deliverable
echo -e "${YELLOW}🎯 Deliverable for this phase:${NC}"
grep -A 5 "Deliverable" "$ROADMAP_DIR/$PHASE_DIR/README.md" | head -10
echo ""

# Quick actions
echo -e "${BLUE}🚀 Quick Actions:${NC}"
echo "  1. Read phase README:    cat $PHASE_DIR/README.md"
echo "  2. Start notes:          $EDITOR $PHASE_DIR/notes.md"
echo "  3. Create deliverable:   cargo new --lib bank-error  (example for phase 01)"
echo "  4. View progress:        cat $ROADMAP_DIR/references/progress_tracker.md"
echo "  5. Weekly schedule:      cat $ROADMAP_DIR/references/weekly_schedule.md"
echo ""

# Rust Book chapters for this phase
echo -e "${BLUE}📚 Rust Book Chapters (VN):${NC}"
RUST_BOOK="/Users/tomthecat/Downloads/Code/rust-book-vn-main/src-vi"
case $PHASE_NUM in
    01) echo "  Ch 9:  $RUST_BOOK/ch09-00-error-handling.md → ch09-03-to-panic-or-not-to-panic.md"
        echo "  Ch 10: $RUST_BOOK/ch10-00-generics.md → ch10-03-lifetime-syntax.md" ;;
    02) echo "  Ch 11: $RUST_BOOK/ch11-00-testing.md → ch11-03-test-organization.md"
        echo "  Ch 12: $RUST_BOOK/ch12-00-an-io-project.md → ch12-06-writing-to-stderr-instead-of-stdout.md" ;;
    03) echo "  Ch 13: $RUST_BOOK/ch13-00-functional-features.md → ch13-04-performance.md" ;;
    04) echo "  Ch 15: $RUST_BOOK/ch15-00-smart-pointers.md → ch15-06-reference-cycles.md"
        echo "  Ch 16: $RUST_BOOK/ch16-00-concurrency.md → ch16-04-extensible-concurrency-sync-and-send.md" ;;
    05) echo "  Ch 17: $RUST_BOOK/ch17-00-async-await.md → ch17-06-futures-tasks-threads.md"
        echo "  Async Book: https://rust-lang.github.io/async-book/" ;;
    06) echo "  Ch 21: $RUST_BOOK/ch21-00-final-project-a-web-server.md → ch21-03-graceful-shutdown-and-cleanup.md"
        echo "  Axum Guide: https://docs.rs/axum/latest/axum/" ;;
    07) echo "  Reference: techschool/simplebank (Go) → Rust port" ;;
    08) echo "  Tonic: https://docs.rs/tonic/latest/tonic/"
        echo "  OpenTelemetry: https://github.com/open-telemetry/opentelemetry-rust" ;;
esac
echo ""

echo -e "${GREEN}✨ Ready to start Phase $PHASE_NUM! Happy learning! 🦀${NC}"
