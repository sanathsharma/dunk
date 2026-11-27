# Dunk

A terminal tool for reviewing changes before they are committed.

## Language

**Changeset**:
The set of file changes dunk displays. With no revision it is the working tree's staged, unstaged and untracked changes together. With a revision or range it is that diff, read-only. A commit view's changeset is what one commit changed compared with its first parent, or with the empty tree for a root commit, also read-only.
_Avoid_: patch, diff (for the whole set)

**Scope**:
Which part of the working tree a changeset covers: all, staged only or unstaged only. Does not apply when a revision is given.

**Revision**:
A git commit-ish or range the user names to select a changeset, such as `HEAD~3` or `main..feature`.

**Commit view**:
The changeset of a single commit, chosen with `--commit`. It differs from naming that commit as a revision, which compares it with the working tree.

**Commit header**:
The row at the top of a commit view with the commit's short hash, subject, author and author date. It also says when the commit is a merge. It stays when the changeset is empty.
_Avoid_: title bar, hunk header (for this row)

**Layout**:
How a diff is drawn: unified (one column) or split (old and new side by side).

**Review**:
Going through a changeset to decide what belongs in the next commit. It ends by staging what the reviewer accepts; the index is the only record of that decision.
_Avoid_: approve, mark as reviewed

**Staged**:
A change that is already in the index and so would go into the next commit. A change that is not is **unstaged**; an untracked file is unstaged until it is added.

**Context**:
The unchanged lines shown above and below a change in a hunk. The `context` setting, or git's default of 3 when unset, gives the default amount. `+` adds 3 lines on each side of the hunk under the cursor, `-` takes 3 away and `=` returns to the default. Hunks whose context touches merge into one.
_Avoid_: expand, collapse (for changing the amount), unchanged lines (as a term)

**Mode**:
What the keys currently do. In normal mode keys move around and act on a file or hunk. In visual mode keys extend a selection of lines. The footer always names the current mode.

**Selection**:
The run of lines a visual-mode action applies to.

**Chord**:
A prefix key followed by one more key, such as `r` then `h`. Pressing the prefix starts the chord and the next key finishes it. `Esc` or any key that is not a follow-up cancels it and does nothing else. A chord has no timeout. Only normal mode has chords. Visual mode acts on its selection with the prefix key alone.
_Avoid_: sequence, pending key, leader

**Chord popup**:
The box in the bottom-right corner of the diff pane that lists the follow-up keys of a pending chord. It appears only after a short delay, so a fast typist never sees it, and it closes when the chord ends.

**Section**:
One of the two groups in the file list: unstaged and staged. A file with both kinds of change appears in both. The diff shown for an entry covers only its own section.

**Config file**:
The TOML file holding the user's standing defaults for settings. A flag on the command line overrides it for one run.

**Setting**:
An option that can be set in the config file and on the command line. Scope, revisions and paths are not settings, because they define a changeset rather than how it is displayed.
_Avoid_: preference, option

**Syntax theme**:
The set of colors used to highlight source code in a diff, chosen with the `theme` setting. It does not color the diff itself (added and removed lines, hunk headers).
_Avoid_: theme (on its own), colorscheme

**Highlight group**:
A named style slot for part of the screen, such as `DiffAdd` for added lines or `Border` for pane borders, with an optional foreground, background and text attributes. Names are CamelCase, after Neovim's. A group the user does not set uses its built-in ANSI default.

**Pan**:
The number of columns the code in the diff is shifted left, set with `h` and `l`. One pan applies to every hunk of the file and to both columns of the split layout. The line numbers, `+`/`-` markers and hunk headers do not move. It returns to 0 when another file is selected.
_Avoid_: horizontal scroll (scroll is vertical)

**Hunk header**:
The row that opens a hunk. It is drawn but never holds the cursor or a selection.

**Hunk separator**:
The thin rule drawn across the pane between two hunks, styled by the `DiffHunkSeparator` highlight group. There is none before the first hunk or after the last. Like the hunk header it never holds the cursor or a selection, and it does not pan.

**Cursor**:
The row key actions apply to in the diff. It is always on a line, never on a hunk header.
_Avoid_: selected row (selection and section already use "select")

**Hunk bar**:
The one-cell bar beside the hunk under the cursor. It is white for an unstaged hunk and blue for a staged one. A hunk in a revision's diff is already committed, so its bar is blue.

**Restore**:
Throwing away working-tree changes of an unstaged entry so they match the index again. It has three sizes: the whole file, one hunk, or a selection of lines. A hunk or line restore removes the chosen added lines and brings back the chosen removed lines, and leaves the rest of the file alone. An untracked file has no index version, so restoring it whole deletes the file, while restoring a hunk or lines of it removes only those lines and keeps the file, even if it ends up empty. A conflicted file restored whole gets its conflict markers back and stays conflicted, and a hunk or line restore on it is refused. It never changes the index and cannot be undone. A staged entry is never restored, and a revision's changeset, being read-only, cannot be either. A selection with no added or removed line is refused.
_Avoid_: discard, revert, reset, checkout

**Nuke**:
Returning every entry of the changeset to `HEAD`, whatever its section: unstaged changes, staged changes and untracked files, which are deleted. A conflicted file is resolved to its `HEAD` version. Ignored files stay. Scope does not narrow it. It cannot be undone. Both restore and nuke ask the user to type a confirmation word first, after listing the files affected.
_Avoid_: restore all, discard all, reset hard
