#zd - go to project directory

function zd
	set name $argv[1]
	set project_path (wiptool project list -l | grep $name)
    if not test -z "$project_path"
	    set project_path (string split "@" $project_path | tail -n 1)
	    cd $project_path
    else 
        echo "project not found: " $name
    end
end

