set dotenv-load
set windows-shell := ["powershell.exe", "-NoLogo", "-Command"]

# watch a day: re-check, re-test and re-lint on every save. e.g. `just work day-01 part1`
work day part:
    cargo watch -w {{day}} -x "check -p {{day}}" -s "just test {{day}} {{part}}" -s "just lint {{day}}"

# run one part against your puzzle input. e.g. `just run day-01 part1`
run day part:
    cargo run -p {{day}} --bin {{part}}

lint day:
    cargo clippy -p {{day}}

test day part:
    cargo nextest run -p {{day}} {{part}}

bench day part:
    cargo bench -p {{day}} --bench {{day}}-bench {{part}}

bench-all:
    cargo bench -q | Out-File -Encoding utf8 benchmarks.txt

# create a new day from daily-template and fetch its input. e.g. `just create day-03`
create day:
    cargo generate --path ./daily-template --name {{day}} --vcs none
    just get-input {{day}}

# Needs a .env file containing SESSION=<your adventofcode.com session cookie>
# (browser dev tools -> Application/Storage -> Cookies -> adventofcode.com -> "session").
# download a day's input into input1.txt and input2.txt. e.g. `just get-input day-03`
get-input day:
    $n = [int]('{{day}}' -replace '^day-', ''); curl.exe -sSf -A 'aoc_2026 input fetcher' -b "session=$env:SESSION" "https://adventofcode.com/2026/day/$n/input" -o '{{day}}/input1.txt'; if ($LASTEXITCODE) { exit 1 }; Copy-Item '{{day}}/input1.txt' '{{day}}/input2.txt'
