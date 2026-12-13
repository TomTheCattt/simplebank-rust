#!/bin/bash
# =====================================================================
# Rust Learning Roadmap - GitHub Tracking Setup
# =====================================================================
# Chạy script này để setup tracking tiến độ học tập qua Git + GitHub
# Yêu cầu: GitHub account, gh CLI (optional)
# =====================================================================

set -e

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m'

REPO_DIR="/Users/tomthecat/simplebank-rust"
ROADMAP_DIR="$REPO_DIR/learning_roadmap"

echo -e "${BLUE}╔══════════════════════════════════════════════════════════════╗${NC}"
echo -e "${BLUE}║   🦀 Rust Learning - GitHub Tracking Setup                  ║${NC}"
echo -e "${BLUE}╚══════════════════════════════════════════════════════════════╝${NC}"
echo ""

# ------------------------------------------------------------------
# Step 1: Check GitHub CLI
# ------------------------------------------------------------------
echo -e "${YELLOW}📋 Step 1: Checking GitHub CLI...${NC}"
if command -v gh &> /dev/null; then
    echo -e "${GREEN}✅ gh CLI found: $(gh --version | head -1)${NC}"
    GH_AVAILABLE=true
else
    echo -e "${YELLOW}⚠️  gh CLI not installed. Will use manual GitHub web setup.${NC}"
    GH_AVAILABLE=false
    echo ""
    echo "Install gh CLI (recommended):"
    echo "  macOS:  brew install gh"
    echo "  Linux:  sudo apt install gh  # or download from github.com/cli/cli"
    echo "  Windows: winget install GitHub.cli"
fi

# ------------------------------------------------------------------
# Step 2: Initialize Git repo if needed
# ------------------------------------------------------------------
echo ""
echo -e "${YELLOW}📋 Step 2: Git Repository...${NC}"
cd "$REPO_DIR"

if [ ! -d .git ]; then
    echo "Initializing git repo..."
    git init
    git branch -M main
else
    echo -e "${GREEN}✅ Git repo already exists${NC}"
fi

# Check remote
if git remote get-url origin &> /dev/null; then
    echo -e "${GREEN}✅ Remote 'origin' configured: $(git remote get-url origin)${NC}"
    REMOTE_EXISTS=true
else
    echo -e "${YELLOW}⚠️  No remote 'origin' configured${NC}"
    REMOTE_EXISTS=false
fi

# ------------------------------------------------------------------
# Step 3: Create initial commit with all files
# ------------------------------------------------------------------
echo ""
echo -e "${YELLOW}📋 Step 3: Creating initial commit...${NC}"

# Add all files (respecting .gitignore)
git add .

# Check if there are changes to commit
if git diff --cached --quiet; then
    echo -e "${GREEN}✅ No new changes to commit${NC}"
else
    git commit -m "🎓 Initial commit: Rust learning roadmap + SimpleBank project

- Add learning_roadmap/ with 8 phases (6-9 months)
- Add SimpleBank Rust project structure (Axum, SQLx, JWT)
- Add templates for daily/weekly tracking
- Add references: cheatsheet, Go→Rust mapping, progress tracker
- Add quickstart.sh for easy phase navigation

Phase 01-08: Foundation → Testing → Functional → Smart Pointers → Async → Web → SimpleBank → gRPC"
    echo -e "${GREEN}✅ Initial commit created${NC}"
fi

# ------------------------------------------------------------------
# Step 4: Create GitHub repo (if gh available)
# ------------------------------------------------------------------
if [ "$GH_AVAILABLE" = true ] && [ "$REMOTE_EXISTS" = false ]; then
    echo ""
    echo -e "${YELLOW}📋 Step 4: Creating GitHub repository...${NC}"
    
    read -p "GitHub repo name (default: rust-learning): " REPO_NAME
    REPO_NAME=${REPO_NAME:-rust-learning}
    
    read -p "Visibility (private/public) [private]: " VISIBILITY
    VISIBILITY=${VISIBILITY:-private}
    
    echo "Creating GitHub repo: $REPO_NAME ($VISIBILITY)..."
    gh repo create "$REPO_NAME" --$VISIBILITY --source=. --remote=origin --push
    
    echo -e "${GREEN}✅ GitHub repo created and pushed${NC}"
elif [ "$GH_AVAILABLE" = true ] && [ "$REMOTE_EXISTS" = true ]; then
    echo ""
    echo -e "${YELLOW}📋 Step 4: Pushing to existing remote...${NC}"
    git push -u origin main
    echo -e "${GREEN}✅ Pushed to origin${NC}"
else
    echo ""
    echo -e "${YELLOW}📋 Step 4: Manual GitHub Setup Required${NC}"
    echo "Since gh CLI not available, please do manually:"
    echo ""
    echo "1. Go to https://github.com/new"
    echo "2. Repository name: rust-learning (or your choice)"
    echo "3. Private (recommended for learning)"
    echo "4. DON'T initialize with README, .gitignore, license"
    echo "5. Click 'Create repository'"
    echo ""
    echo "Then run these commands:"
    echo "  cd $REPO_DIR"
    echo "  git remote add origin https://github.com/YOUR_USERNAME/rust-learning.git"
    echo "  git push -u origin main"
    echo ""
    read -p "Press Enter after you've created the GitHub repo and added remote..."
    
    # Try push anyway
    if git remote get-url origin &> /dev/null; then
        git push -u origin main
        echo -e "${GREEN}✅ Pushed to GitHub${NC}"
    fi
fi

# ------------------------------------------------------------------
# Step 5: Setup GitHub Project (if gh available)
# ------------------------------------------------------------------
if [ "$GH_AVAILABLE" = true ]; then
    echo ""
    echo -e "${YELLOW}📋 Step 5: Setting up GitHub Project board...${NC}"
    
    # Get repo info
    REPO_OWNER=$(gh repo view --json owner -q .owner.login)
    REPO_NAME=$(gh repo view --json name -q .name)
    
    echo "Creating project board..."
    PROJECT_URL=$(gh project create --title "Rust Learning Roadmap" --owner "$REPO_OWNER" --format json | jq -r '.url')
    
    echo -e "${GREEN}✅ Project created: $PROJECT_URL${NC}"
    
    # Add fields
    echo "Adding custom fields..."
    gh project field-create "$PROJECT_URL" --name "Phase" --single-select-option "Phase 01: Foundation" --single-select-option "Phase 02: Testing & I/O" --single-select-option "Phase 03: Functional" --single-select-option "Phase 04: Smart Pointers" --single-select-option "Phase 05: Async" --single-select-option "Phase 06: Web Server" --single-select-option "Phase 07: SimpleBank HTTP" --single-select-option "Phase 08: gRPC + Production" 2>/dev/null || true
    
    gh project field-create "$PROJECT_URL" --name "Status" --single-select-option "📚 Backlog" --single-select-option "🎯 This Week" --single-select-option "🔄 In Progress" --single-select-option "👀 Code Review" --single-select-option "✅ Done" 2>/dev/null || true
    
    gh project field-create "$PROJECT_URL" --name "Week" --type number 2>/dev/null || true
    
    echo -e "${GREEN}✅ Project fields added${NC}"
    
    # Create milestones
    echo "Creating milestones..."
    for i in {1..8}; do
        PHASE_NAMES=("Foundation" "Testing & I/O" "Functional" "Smart Pointers" "Async" "Web Server" "SimpleBank HTTP" "gRPC + Production")
        WEEK=$((i * 4 + 2))  # rough estimate
        DUE_DATE=$(date -v+${WEEK}w +%Y-%m-%d 2>/dev/null || date -d "+${WEEK} weeks" +%Y-%m-%d)
        gh api repos/$REPO_OWNER/$REPO_NAME/milestones -f title="Phase 0$i: ${PHASE_NAMES[$((i-1))]}" -f due_on="${DUE_DATE}T23:59:59Z" 2>/dev/null || true
    done
    echo -e "${GREEN}✅ Milestones created${NC}"
fi

# ------------------------------------------------------------------
# Step 6: Create starter issues
# ------------------------------------------------------------------
if [ "$GH_AVAILABLE" = true ]; then
    echo ""
    echo -e "${YELLOW}📋 Step 6: Creating starter issues for Phase 01...${NC}"
    
    REPO_OWNER=$(gh repo view --json owner -q .owner.login)
    REPO_NAME=$(gh repo view --json name -q .name)
    
    # Phase 01 issues
    cat > /tmp/phase01_issues.json << 'ISSUES'
[
  {"title": "Ch 9.1: panic! vs Result - Read & Examples", "labels": ["phase-01", "learning"], "milestone": "Phase 01: Foundation"},
  {"title": "Ch 9.2: Result, ?, error propagation - Exercises", "labels": ["phase-01", "learning"], "milestone": "Phase 01: Foundation"},
  {"title": "Ch 9.3: Custom error type with thiserror", "labels": ["phase-01", "learning"], "milestone": "Phase 01: Foundation"},
  {"title": "Ch 9.4: anyhow for application errors", "labels": ["phase-01", "learning"], "milestone": "Phase 01: Foundation"},
  {"title": "Ch 10.1: Generics syntax, Option<T>, Result<T,E>", "labels": ["phase-01", "learning"], "milestone": "Phase 01: Foundation"},
  {"title": "Ch 10.2: Traits - define, implement, default", "labels": ["phase-01", "learning"], "milestone": "Phase 01: Foundation"},
  {"title": "Ch 10.2: Trait objects (dyn Trait) vs impl Trait", "labels": ["phase-01", "learning"], "milestone": "Phase 01: Foundation"},
  {"title": "Ch 10.3: Lifetimes syntax & elision rules", "labels": ["phase-01", "learning"], "milestone": "Phase 01: Foundation"},
  {"title": "Deliverable: Create bank-error crate", "labels": ["phase-01", "deliverable"], "milestone": "Phase 01: Foundation", "body": "Requirements:\n- AppError enum: NotFound, Validation, Database, Internal, Unauthorized\n- From<sqlx::Error> implementation\n- ErrorContext trait with .context()\n- 100% test coverage\n- cargo doc --no-deps pass"}
]
ISSUES
    
    for issue in $(cat /tmp/phase01_issues.json | jq -c '.[]'); do
        TITLE=$(echo "$issue" | jq -r '.title')
        BODY=$(echo "$issue" | jq -r '.body // ""')
        LABELS=$(echo "$issue" | jq -r '.labels | join(",")')
        MILESTONE=$(echo "$issue" | jq -r '.milestone')
        
        gh issue create --repo "$REPO_OWNER/$REPO_NAME" --title "$TITLE" --body "$BODY" --label "$LABELS" --milestone "$MILESTONE" > /dev/null 2>&1 || true
    done
    
    echo -e "${GREEN}✅ Phase 01 issues created${NC}"
fi

# ------------------------------------------------------------------
# Step 7: Summary
# ------------------------------------------------------------------
echo ""
echo -e "${BLUE}╔══════════════════════════════════════════════════════════════╗${NC}"
echo -e "${BLUE}║                    🎉 SETUP COMPLETE!                       ║${NC}"
echo -e "${BLUE}╚══════════════════════════════════════════════════════════════╝${NC}"
echo ""
echo -e "${GREEN}✅ Git repo initialized & committed${NC}"
if [ "$REMOTE_EXISTS" = true ] || [ "$GH_AVAILABLE" = true ]; then
    echo -e "${GREEN}✅ Pushed to GitHub${NC}"
fi
if [ "$GH_AVAILABLE" = true ]; then
    echo -e "${GREEN}✅ GitHub Project board created${NC}"
    echo -e "${GREEN}✅ Milestones created (8 phases)${NC}"
    echo -e "${GREEN}✅ Phase 01 issues created${NC}"
fi
echo -e "${GREEN}✅ .gitignore excludes learning_roadmap/ (personal notes)${NC}"
echo ""
echo -e "${YELLOW}📱 Multi-device workflow:${NC}"
echo "  1. On any device: git clone https://github.com/USER/rust-learning.git"
echo "  2. Daily: git pull → learn → git add learning_roadmap/phaseXX/notes.md → git commit -m \"Phase XX: notes\" → git push"
echo "  3. Weekly: Update progress_tracker.md, create GitHub issues for next week"
echo ""
echo -e "${YELLOW}📋 Key files to track in Git:${NC}"
echo "  - learning_roadmap/references/progress_tracker.md  (shared progress)"
echo "  - learning_roadmap/phase*/notes.md                 (your notes)"
echo "  - learning_roadmap/quickstart.sh                   (tooling)"
echo ""
echo -e "${YELLOW}🚫 Files NOT tracked (in .gitignore):${NC}"
echo "  - learning_roadmap/ (entire folder - personal)"
echo "  - target/, .env, *.log, .DS_Store"
echo ""
echo -e "${BLUE}Next steps:${NC}"
echo "  1. Open GitHub Project board → move issues to 'This Week'"
echo "  2. Run: ./learning_roadmap/quickstart.sh 01"
echo "  3. Start Phase 01: Read Ch 9, write notes, build bank-error crate"
echo ""
