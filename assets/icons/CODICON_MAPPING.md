# Codicon mapping

Interface icons in this directory whose artwork comes from Codicons
(`@vscode/codicons` 0.0.46-24, `src/icons/<name>.svg`, CC BY 4.0, see `LICENSES`).
The file name and `IconName` stay Zed's; only the artwork is replaced.
Every other icon keeps Zed's artwork.

To redo the conversion (for example after a Codicons update): get the package with
`npm pack @vscode/codicons`, and for each row below copy `src/icons/<codicon>.svg` over
`assets/icons/<zed icon file>`, giving it the root
`<svg width="16" height="16" viewBox="0 0 16 16" fill="black" xmlns="http://www.w3.org/2000/svg">`
in place of the original `fill="currentColor"` one and keeping the paths. The few
codicons drawn on a 24 unit grid (`debug`, `files`, `settings-gear`, `terminal`) get
their path coordinates scaled by 2/3, as the icon font does.

| Zed icon file | Codicon |
|---|---|
| `ai_edit.svg` | `edit-sparkle` |
| `archive.svg` | `archive` |
| `arrow_circle.svg` | `refresh` |
| `arrow_down.svg` | `arrow-down` |
| `arrow_left.svg` | `arrow-left` |
| `arrow_right.svg` | `arrow-right` |
| `arrow_right_left.svg` | `arrow-swap` |
| `arrow_up.svg` | `arrow-up` |
| `at_sign.svg` | `mention` |
| `attach.svg` | `attach` |
| `audio_off.svg` | `mute` |
| `audio_on.svg` | `unmute` |
| `bell.svg` | `bell` |
| `bell_dot.svg` | `bell-dot` |
| `bell_off.svg` | `bell-slash` |
| `bell_ring.svg` | `bell` |
| `binary.svg` | `file-binary` |
| `blocks.svg` | `extensions` |
| `book.svg` | `book` |
| `book_copy.svg` | `library` |
| `bookmark.svg` | `bookmark` |
| `box.svg` | `package` |
| `case_sensitive.svg` | `case-sensitive` |
| `chat.svg` | `comment-discussion` |
| `check.svg` | `check` |
| `check_double.svg` | `check-all` |
| `chevron_down.svg` | `chevron-down` |
| `chevron_down_up.svg` | `fold` |
| `chevron_left.svg` | `chevron-left` |
| `chevron_right.svg` | `chevron-right` |
| `chevron_up.svg` | `chevron-up` |
| `chevron_up_down.svg` | `unfold` |
| `circle.svg` | `circle-filled` |
| `circle_help.svg` | `question` |
| `clock.svg` | `history` |
| `close.svg` | `close` |
| `cloud_download.svg` | `cloud-download` |
| `code.svg` | `code` |
| `copy.svg` | `copy` |
| `crosshair.svg` | `target` |
| `dash.svg` | `dash` |
| `database_zap.svg` | `database` |
| `debug.svg` | `debug` |
| `debug_breakpoint.svg` | `circle-filled` |
| `debug_continue.svg` | `debug-continue` |
| `debug_detach.svg` | `debug-disconnect` |
| `debug_disabled_breakpoint.svg` | `circle` |
| `debug_disabled_log_breakpoint.svg` | `debug-breakpoint-log-unverified` |
| `debug_ignore_breakpoints.svg` | `activate-breakpoints` |
| `debug_log_breakpoint.svg` | `debug-breakpoint-log` |
| `debug_pause.svg` | `debug-pause` |
| `debug_step_into.svg` | `debug-step-into` |
| `debug_step_out.svg` | `debug-step-out` |
| `debug_step_over.svg` | `debug-step-over` |
| `diff.svg` | `git-compare` |
| `diff_split.svg` | `diff` |
| `diff_unified.svg` | `diff-single` |
| `download.svg` | `download` |
| `ellipsis.svg` | `ellipsis` |
| `envelope.svg` | `mail` |
| `eraser.svg` | `eraser` |
| `exit.svg` | `sign-out` |
| `expand_down.svg` | `fold-down` |
| `expand_up.svg` | `fold-up` |
| `expand_vertical.svg` | `unfold` |
| `eye.svg` | `eye` |
| `eye_off.svg` | `eye-closed` |
| `file.svg` | `file` |
| `file_code.svg` | `file-code` |
| `file_diff.svg` | `diff-single` |
| `file_lock.svg` | `lock` |
| `file_markdown.svg` | `markdown` |
| `file_multiple.svg` | `files` |
| `file_text_outlined.svg` | `file-text` |
| `file_tree.svg` | `files` |
| `filter.svg` | `filter` |
| `flame.svg` | `flame` |
| `fold_vertical.svg` | `fold` |
| `folder.svg` | `folder` |
| `folder_add.svg` | `new-folder` |
| `folder_open.svg` | `folder-opened` |
| `font_size.svg` | `text-size` |
| `font_weight.svg` | `bold` |
| `generic_close.svg` | `chrome-close` |
| `generic_maximize.svg` | `chrome-maximize` |
| `generic_minimize.svg` | `chrome-minimize` |
| `generic_restore.svg` | `chrome-restore` |
| `git_branch.svg` | `git-branch` |
| `git_commit.svg` | `git-commit` |
| `git_merge_conflict.svg` | `git-merge` |
| `git_worktree.svg` | `worktree` |
| `hash.svg` | `symbol-numeric` |
| `history_rerun.svg` | `history` |
| `image.svg` | `file-media` |
| `info.svg` | `info` |
| `json.svg` | `json` |
| `keyboard.svg` | `record-keys` |
| `link.svg` | `link` |
| `list_collapse.svg` | `collapse-all` |
| `list_todo.svg` | `checklist` |
| `list_tree.svg` | `list-tree` |
| `list_x.svg` | `clear-all` |
| `load_circle.svg` | `loading` |
| `location_edit.svg` | `location` |
| `lock.svg` | `lock` |
| `lock_off.svg` | `unlock` |
| `magnifying_glass.svg` | `search` |
| `maximize.svg` | `screen-full` |
| `menu.svg` | `menu` |
| `mic.svg` | `mic` |
| `minimize.svg` | `screen-normal` |
| `notepad.svg` | `note` |
| `paperclip.svg` | `attach` |
| `pencil.svg` | `edit` |
| `person.svg` | `account` |
| `pin.svg` | `pinned` |
| `play_filled.svg` | `play` |
| `play_outlined.svg` | `play` |
| `plus.svg` | `add` |
| `public.svg` | `broadcast` |
| `pull_request.svg` | `git-pull-request` |
| `quote.svg` | `quote` |
| `regex.svg` | `regex` |
| `replace.svg` | `replace` |
| `replace_all.svg` | `replace-all` |
| `rerun.svg` | `debug-rerun` |
| `return.svg` | `newline` |
| `rotate_ccw.svg` | `discard` |
| `rotate_cw.svg` | `refresh` |
| `send.svg` | `send` |
| `server.svg` | `server` |
| `settings.svg` | `settings-gear` |
| `share.svg` | `share` |
| `sparkle.svg` | `sparkle` |
| `split.svg` | `split-horizontal` |
| `square_dot.svg` | `diff-modified` |
| `square_minus.svg` | `diff-removed` |
| `square_plus.svg` | `diff-added` |
| `star.svg` | `star-empty` |
| `star_filled.svg` | `star-full` |
| `stop.svg` | `debug-stop` |
| `terminal.svg` | `terminal` |
| `terminal_alt.svg` | `terminal` |
| `text_snippet.svg` | `symbol-snippet` |
| `text_wrap.svg` | `word-wrap` |
| `thread.svg` | `comment` |
| `threads_sidebar_left_closed.svg` | `layout-sidebar-left-off` |
| `threads_sidebar_left_open.svg` | `layout-sidebar-left` |
| `threads_sidebar_right_closed.svg` | `layout-sidebar-right-off` |
| `threads_sidebar_right_open.svg` | `layout-sidebar-right` |
| `thumbs_down.svg` | `thumbsdown` |
| `thumbs_up.svg` | `thumbsup` |
| `todo_complete.svg` | `pass` |
| `todo_pending.svg` | `circle-large` |
| `tool_copy.svg` | `copy` |
| `tool_delete_file.svg` | `trash` |
| `tool_diagnostics.svg` | `warning` |
| `tool_hammer.svg` | `tools` |
| `tool_notification.svg` | `bell` |
| `tool_pencil.svg` | `edit` |
| `tool_search.svg` | `search` |
| `tool_terminal.svg` | `terminal` |
| `tool_think.svg` | `lightbulb` |
| `tool_web.svg` | `globe` |
| `trash.svg` | `trash` |
| `triangle.svg` | `triangle-up` |
| `triangle_right.svg` | `triangle-right` |
| `undo.svg` | `discard` |
| `unpin.svg` | `unpin` |
| `user_group.svg` | `organization` |
| `warning.svg` | `warning` |
| `whole_word.svg` | `whole-word` |
| `x_circle.svg` | `error` |
| `file_icons/chevron_down.svg` | `chevron-down` |
| `file_icons/chevron_left.svg` | `chevron-left` |
| `file_icons/chevron_right.svg` | `chevron-right` |
| `file_icons/chevron_up.svg` | `chevron-up` |
| `file_icons/folder.svg` | `folder` |
| `file_icons/folder_open.svg` | `folder-opened` |

Additional completion aliases follow the package mapping: method, function and
constructor share `symbol-method`; module uses `symbol-namespace`; unit uses
`symbol-ruler`; value uses `symbol-enum`; struct uses `symbol-structure`;
type-parameter uses `symbol-parameter`; reference uses `go-to-file`; text uses
`symbol-key`. Snippets and folders reuse the mapped `text_snippet.svg` and
`folder.svg` artwork above.

| Zed icon file | Codicon |
|---|---|
| `layout_panel.svg` | `layout-panel` |
| `layout_panel_off.svg` | `layout-panel-off` |
| `list_selection.svg` | `list-selection` |
| `symbol_class.svg` | `symbol-class` |
| `symbol_color.svg` | `symbol-color` |
| `symbol_constant.svg` | `symbol-constant` |
| `symbol_enum.svg` | `symbol-enum` |
| `symbol_enum_member.svg` | `symbol-enum-member` |
| `symbol_event.svg` | `symbol-event` |
| `symbol_field.svg` | `symbol-field` |
| `symbol_file.svg` | `symbol-file` |
| `symbol_interface.svg` | `symbol-interface` |
| `symbol_keyword.svg` | `symbol-keyword` |
| `symbol_method.svg` | `symbol-method` |
| `symbol_namespace.svg` | `symbol-namespace` |
| `symbol_operator.svg` | `symbol-operator` |
| `symbol_parameter.svg` | `symbol-parameter` |
| `symbol_property.svg` | `symbol-property` |
| `symbol_ruler.svg` | `symbol-ruler` |
| `symbol_structure.svg` | `symbol-structure` |
| `symbol_variable.svg` | `symbol-variable` |
| `symbol_reference.svg` | `go-to-file` |
| `symbol_text.svg` | `symbol-key` |

The two `threads_sidebar_left_*` assets derive from the listed official
Codicons with the strip edge moved from x=7 to x=5 (and the closed interior
edge from x=6 to x=4), matching the narrower strip in the reference. Keep
these coordinate adjustments when redoing the conversion.
