# Print an optspec for argparse to handle cmd's options that are independent of any subcommand.
function __fish_wiptool_cli_global_optspecs
    string join \n debug v/verbose d/db-path= h/help V/version
end

function __fish_wiptool_cli_needs_command
    # Figure out if the current invocation already has a command.
    set -l cmd (commandline -opc)
    set -e cmd[1]
    argparse -s (__fish_wiptool_cli_global_optspecs) -- $cmd 2>/dev/null
    or return
    if set -q argv[1]
        # Also print the command, so this can be used to figure out what it is.
        echo $argv[1]
        return 1
    end
    return 0
end

function __fish_wiptool_cli_using_subcommand
    set -l cmd (__fish_wiptool_cli_needs_command)
    test -z "$cmd"
    and return 1
    contains -- $cmd[1] $argv
end

complete -c wiptool-cli -n "__fish_wiptool_cli_needs_command" -s d -l db-path -r -F
complete -c wiptool-cli -n "__fish_wiptool_cli_needs_command" -l debug
complete -c wiptool-cli -n "__fish_wiptool_cli_needs_command" -s v -l verbose
complete -c wiptool-cli -n "__fish_wiptool_cli_needs_command" -s h -l help -d 'Print help'
complete -c wiptool-cli -n "__fish_wiptool_cli_needs_command" -s V -l version -d 'Print version'
complete -c wiptool-cli -n "__fish_wiptool_cli_needs_command" -f -a "task"
complete -c wiptool-cli -n "__fish_wiptool_cli_needs_command" -f -a "project"
complete -c wiptool-cli -n "__fish_wiptool_cli_needs_command" -f -a "milestone"
complete -c wiptool-cli -n "__fish_wiptool_cli_needs_command" -f -a "completion" -d 'generate shell completions'
complete -c wiptool-cli -n "__fish_wiptool_cli_needs_command" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand task; and not __fish_seen_subcommand_from add list mark promote rename delete edit help" -s h -l help -d 'Print help'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand task; and not __fish_seen_subcommand_from add list mark promote rename delete edit help" -f -a "add" -d 'Add a task to a project milestone'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand task; and not __fish_seen_subcommand_from add list mark promote rename delete edit help" -f -a "list" -d 'List tasks in a project milestone'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand task; and not __fish_seen_subcommand_from add list mark promote rename delete edit help" -f -a "mark" -d 'Mark a task as pending or done'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand task; and not __fish_seen_subcommand_from add list mark promote rename delete edit help" -f -a "promote" -d 'Promote a task into a project'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand task; and not __fish_seen_subcommand_from add list mark promote rename delete edit help" -f -a "rename" -d 'Rename a task while preserving its data'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand task; and not __fish_seen_subcommand_from add list mark promote rename delete edit help" -f -a "delete" -d 'Delete a task from a project milestone'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand task; and not __fish_seen_subcommand_from add list mark promote rename delete edit help" -f -a "edit" -d 'Edit a task\'s optional metadata'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand task; and not __fish_seen_subcommand_from add list mark promote rename delete edit help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand task; and __fish_seen_subcommand_from add" -l difficulty -r
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand task; and __fish_seen_subcommand_from add" -l priority -r
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand task; and __fish_seen_subcommand_from add" -l time-estimate -r
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand task; and __fish_seen_subcommand_from add" -s m -l milestone -r
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand task; and __fish_seen_subcommand_from add" -s d -l done
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand task; and __fish_seen_subcommand_from add" -s o -l overwrite
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand task; and __fish_seen_subcommand_from add" -s h -l help -d 'Print help'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand task; and __fish_seen_subcommand_from list" -s m -l milestone -r
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand task; and __fish_seen_subcommand_from list" -l done
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand task; and __fish_seen_subcommand_from list" -l todo
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand task; and __fish_seen_subcommand_from list" -s h -l help -d 'Print help'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand task; and __fish_seen_subcommand_from mark" -s d -l done
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand task; and __fish_seen_subcommand_from mark" -s h -l help -d 'Print help'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand task; and __fish_seen_subcommand_from promote" -s h -l help -d 'Print help'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand task; and __fish_seen_subcommand_from rename" -s m -l milestone -r
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand task; and __fish_seen_subcommand_from rename" -s h -l help -d 'Print help'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand task; and __fish_seen_subcommand_from delete" -s h -l help -d 'Print help'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand task; and __fish_seen_subcommand_from edit" -l difficulty -r
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand task; and __fish_seen_subcommand_from edit" -l priority -r
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand task; and __fish_seen_subcommand_from edit" -l time-estimate -r
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand task; and __fish_seen_subcommand_from edit" -s m -l milestone -r
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand task; and __fish_seen_subcommand_from edit" -l remove-difficulty
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand task; and __fish_seen_subcommand_from edit" -l remove-priority
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand task; and __fish_seen_subcommand_from edit" -l remove-time-estimate
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand task; and __fish_seen_subcommand_from edit" -s h -l help -d 'Print help'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand task; and __fish_seen_subcommand_from help" -f -a "add" -d 'Add a task to a project milestone'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand task; and __fish_seen_subcommand_from help" -f -a "list" -d 'List tasks in a project milestone'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand task; and __fish_seen_subcommand_from help" -f -a "mark" -d 'Mark a task as pending or done'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand task; and __fish_seen_subcommand_from help" -f -a "promote" -d 'Promote a task into a project'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand task; and __fish_seen_subcommand_from help" -f -a "rename" -d 'Rename a task while preserving its data'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand task; and __fish_seen_subcommand_from help" -f -a "delete" -d 'Delete a task from a project milestone'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand task; and __fish_seen_subcommand_from help" -f -a "edit" -d 'Edit a task\'s optional metadata'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand task; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand project; and not __fish_seen_subcommand_from delete init list new rename help" -s h -l help -d 'Print help'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand project; and not __fish_seen_subcommand_from delete init list new rename help" -f -a "delete" -d 'Stop tracking a project'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand project; and not __fish_seen_subcommand_from delete init list new rename help" -f -a "init" -d 'Track a project from an existing status file'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand project; and not __fish_seen_subcommand_from delete init list new rename help" -f -a "list" -d 'List tracked projects'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand project; and not __fish_seen_subcommand_from delete init list new rename help" -f -a "new" -d 'Create and track a new project'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand project; and not __fish_seen_subcommand_from delete init list new rename help" -f -a "rename" -d 'Rename a tracked project'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand project; and not __fish_seen_subcommand_from delete init list new rename help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand project; and __fish_seen_subcommand_from delete" -l soft-delete
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand project; and __fish_seen_subcommand_from delete" -s h -l help -d 'Print help'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand project; and __fish_seen_subcommand_from init" -s h -l help -d 'Print help'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand project; and __fish_seen_subcommand_from list" -l sort-by -r -f -a "name\t''
completion\t''
category\t''"
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand project; and __fish_seen_subcommand_from list" -l kinds -r
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand project; and __fish_seen_subcommand_from list" -l status -r
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand project; and __fish_seen_subcommand_from list" -l exact-status -r
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand project; and __fish_seen_subcommand_from list" -s l -l location
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand project; and __fish_seen_subcommand_from list" -s s -l state
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand project; and __fish_seen_subcommand_from list" -s h -l help -d 'Print help'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand project; and __fish_seen_subcommand_from new" -s l -l location -r -F
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand project; and __fish_seen_subcommand_from new" -s s -l storage-location -r -F
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand project; and __fish_seen_subcommand_from new" -s S -l storage-in-data
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand project; and __fish_seen_subcommand_from new" -s h -l help -d 'Print help'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand project; and __fish_seen_subcommand_from rename" -s h -l help -d 'Print help'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand project; and __fish_seen_subcommand_from help" -f -a "delete" -d 'Stop tracking a project'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand project; and __fish_seen_subcommand_from help" -f -a "init" -d 'Track a project from an existing status file'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand project; and __fish_seen_subcommand_from help" -f -a "list" -d 'List tracked projects'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand project; and __fish_seen_subcommand_from help" -f -a "new" -d 'Create and track a new project'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand project; and __fish_seen_subcommand_from help" -f -a "rename" -d 'Rename a tracked project'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand project; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand milestone; and not __fish_seen_subcommand_from add list rename set set-status help" -s h -l help -d 'Print help'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand milestone; and not __fish_seen_subcommand_from add list rename set set-status help" -f -a "add" -d 'Add a milestone to a project'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand milestone; and not __fish_seen_subcommand_from add list rename set set-status help" -f -a "list" -d 'List a project\'s milestones'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand milestone; and not __fish_seen_subcommand_from add list rename set set-status help" -f -a "rename" -d 'Rename a milestone while preserving its tasks'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand milestone; and not __fish_seen_subcommand_from add list rename set set-status help" -f -a "set" -d 'Select a project\'s current milestone'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand milestone; and not __fish_seen_subcommand_from add list rename set set-status help" -f -a "set-status" -d 'Change a milestone\'s status'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand milestone; and not __fish_seen_subcommand_from add list rename set set-status help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand milestone; and __fish_seen_subcommand_from add" -l status -r
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand milestone; and __fish_seen_subcommand_from add" -l version -r
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand milestone; and __fish_seen_subcommand_from add" -s h -l help -d 'Print help'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand milestone; and __fish_seen_subcommand_from list" -s h -l help -d 'Print help'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand milestone; and __fish_seen_subcommand_from rename" -s h -l help -d 'Print help'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand milestone; and __fish_seen_subcommand_from set" -s h -l help -d 'Print help'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand milestone; and __fish_seen_subcommand_from set-status" -s h -l help -d 'Print help'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand milestone; and __fish_seen_subcommand_from help" -f -a "add" -d 'Add a milestone to a project'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand milestone; and __fish_seen_subcommand_from help" -f -a "list" -d 'List a project\'s milestones'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand milestone; and __fish_seen_subcommand_from help" -f -a "rename" -d 'Rename a milestone while preserving its tasks'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand milestone; and __fish_seen_subcommand_from help" -f -a "set" -d 'Select a project\'s current milestone'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand milestone; and __fish_seen_subcommand_from help" -f -a "set-status" -d 'Change a milestone\'s status'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand milestone; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand completion" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand help; and not __fish_seen_subcommand_from task project milestone completion help" -f -a "task"
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand help; and not __fish_seen_subcommand_from task project milestone completion help" -f -a "project"
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand help; and not __fish_seen_subcommand_from task project milestone completion help" -f -a "milestone"
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand help; and not __fish_seen_subcommand_from task project milestone completion help" -f -a "completion" -d 'generate shell completions'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand help; and not __fish_seen_subcommand_from task project milestone completion help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand help; and __fish_seen_subcommand_from task" -f -a "add" -d 'Add a task to a project milestone'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand help; and __fish_seen_subcommand_from task" -f -a "list" -d 'List tasks in a project milestone'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand help; and __fish_seen_subcommand_from task" -f -a "mark" -d 'Mark a task as pending or done'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand help; and __fish_seen_subcommand_from task" -f -a "promote" -d 'Promote a task into a project'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand help; and __fish_seen_subcommand_from task" -f -a "rename" -d 'Rename a task while preserving its data'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand help; and __fish_seen_subcommand_from task" -f -a "delete" -d 'Delete a task from a project milestone'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand help; and __fish_seen_subcommand_from task" -f -a "edit" -d 'Edit a task\'s optional metadata'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand help; and __fish_seen_subcommand_from project" -f -a "delete" -d 'Stop tracking a project'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand help; and __fish_seen_subcommand_from project" -f -a "init" -d 'Track a project from an existing status file'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand help; and __fish_seen_subcommand_from project" -f -a "list" -d 'List tracked projects'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand help; and __fish_seen_subcommand_from project" -f -a "new" -d 'Create and track a new project'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand help; and __fish_seen_subcommand_from project" -f -a "rename" -d 'Rename a tracked project'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand help; and __fish_seen_subcommand_from milestone" -f -a "add" -d 'Add a milestone to a project'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand help; and __fish_seen_subcommand_from milestone" -f -a "list" -d 'List a project\'s milestones'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand help; and __fish_seen_subcommand_from milestone" -f -a "rename" -d 'Rename a milestone while preserving its tasks'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand help; and __fish_seen_subcommand_from milestone" -f -a "set" -d 'Select a project\'s current milestone'
complete -c wiptool-cli -n "__fish_wiptool_cli_using_subcommand help; and __fish_seen_subcommand_from milestone" -f -a "set-status" -d 'Change a milestone\'s status'
