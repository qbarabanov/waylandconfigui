#!/usr/bin/env bash
# Shift the author and committer dates of commits by a relative offset.
#
# Rewrites history with git-filter-branch: every rewritten commit gets a new
# hash, while the old history stays reachable under refs/original/.
# Requires git and a GNU-compatible `date -d` (Linux, WSL, Git Bash on Windows).
set -euo pipefail

usage() {
    cat <<'EOF'
Usage: scripts/shift-commit-dates.sh <offset> [rev-list arguments...]

Shifts both the author date and the committer date of every rewritten commit
by a relative offset (GNU date syntax). Time of day, timezone and commit order
are preserved.

Examples:
  scripts/shift-commit-dates.sh "+5 days"
  scripts/shift-commit-dates.sh "-2 hours"
  scripts/shift-commit-dates.sh "+1 week" --all
  scripts/shift-commit-dates.sh "+3 days" main

Without extra arguments every local branch and tag is rewritten (--all).
Extra arguments are passed to git-filter-branch as git rev-list arguments.

After the rewrite:
  - old commits stay reachable as backups under refs/original/;
  - all rewritten commits get new hashes;
  - publishing needs: git push --force-with-lease (tell collaborators first);
  - delete backups once satisfied:
      git for-each-ref --format='delete %(refname)' refs/original | git update-ref --stdin
EOF
}

die() {
    echo "error: $*" >&2
    exit 2
}

if [ "$#" -eq 0 ]; then
    usage >&2
    exit 2
fi
case "$1" in
    -h|--help)
        usage
        exit 0
        ;;
esac

offset="$1"
shift

git rev-parse --git-dir >/dev/null 2>&1 || die "not inside a git repository"
git rev-parse --verify HEAD >/dev/null 2>&1 || die "the repository has no commits yet"
command -v git >/dev/null 2>&1 || die "git is required"
command -v date >/dev/null 2>&1 || die "date is required"

if ! date -u -d "2000-01-01T00:00:00Z +1 day" +%s >/dev/null 2>&1; then
    die "date must be GNU-compatible (it has to support 'date -d \"...Z +1 day\"'); on macOS install coreutils"
fi

case "$offset" in
    [+-]*) ;;
    *) die "offset must start with + or - (examples: '+5 days', '-2 hours')" ;;
esac
if ! date -u -d "2000-01-01T00:00:00Z $offset" +%s >/dev/null 2>&1; then
    die "invalid offset '$offset' (GNU date examples: '+5 days', '-2 hours', '+1 month')"
fi

rev_args=("$@")
if [ "${#rev_args[@]}" -eq 0 ]; then
    rev_args=(--all)
fi

# Runs inside git-filter-branch under /bin/sh, so keep it POSIX-compatible.
# git-filter-branch passes dates as "@<epoch> <+HHMM>".
export WC_DATE_OFFSET="$offset"
export FILTER_BRANCH_SQUELCH_WARNING=1
date_filter='
shift_date() {
    value=$1
    tz=+0000
    case "$value" in
        @*)
            rest=${value#@}
            epoch=${rest%% *}
            if [ "$rest" != "$epoch" ]; then
                tz=${rest#* }
            fi
            ;;
        *)
            epoch=$(date -d "$value" +%s) || exit 1
            tz=$(date -d "$value" +%z) || exit 1
            ;;
    esac
    tz_neg=$(date -u -d "1970-01-01T00:00:00$tz" +%s) || exit 1
    tz_seconds=$((0 - tz_neg))
    wall=$((epoch + tz_seconds))
    wall_text=$(date -u -d "@$wall" +%Y-%m-%dT%H:%M:%S) || exit 1
    # The trailing Z is required: without it GNU date parses "+5" as a timezone.
    shifted_wall=$(date -u -d "${wall_text}Z $WC_DATE_OFFSET" +%s) || exit 1
    shifted=$((shifted_wall - tz_seconds))
    printf "@%s %s" "$shifted" "$tz"
}

GIT_AUTHOR_DATE=$(shift_date "$GIT_AUTHOR_DATE") || exit 1
GIT_COMMITTER_DATE=$(shift_date "$GIT_COMMITTER_DATE") || exit 1
export GIT_AUTHOR_DATE GIT_COMMITTER_DATE
'

before=$(git rev-parse --short HEAD)
echo "Rewriting history: shifting author and committer dates by '$offset'..."
if ! git filter-branch --env-filter "$date_filter" -- "${rev_args[@]}"; then
    echo "error: git filter-branch failed; the original history is still on your branches or under refs/original/" >&2
    exit 1
fi

after=$(git rev-parse --short HEAD)
echo
echo "Done. Date offset: $offset"
if [ "$before" != "$after" ]; then
    echo "HEAD moved from $before to $after (dates changed, so hashes changed)."
else
    echo "HEAD stayed at $after (no commits matched the selection, or nothing changed)."
fi
echo "Inspect the result:"
echo "  git log --all --format='%h %ad %cd %s' --date=iso"
echo "Original history is kept under refs/original/."
echo "Push with: git push --force-with-lease"
