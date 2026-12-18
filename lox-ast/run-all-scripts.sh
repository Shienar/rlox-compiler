#!/usr/bin/env bash

scripts=(scripts/*.lox)

for script in "${scripts[@]}"; do
    echo $script

    output=$(cargo run --quiet -- "$script" 2>&1)

    if grep -qi 'Error' <<< "$output"; then
        echo -e "\tError!"
        printf '%s\n' "$output"
        exit 1
    else
        echo -e "\tSuccess!"
    fi
done
