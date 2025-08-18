cargo build -p {{cookiecutter.project_name}} --release
rm -rf ~/.lv2/{{cookiecutter.project_name}}.lv2
cp ./target/release/{{cookiecutter.project_name}}.so ./buzz.lv2/{{cookiecutter.project_name}}.so
cp -r ./buzz.lv2/ ~/.lv2/{{cookiecutter.project_name}}.lv2
