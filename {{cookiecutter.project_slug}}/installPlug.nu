cargo build -p buzz --release
rm -rf ~/.lv2/buzz.lv2
cp ./target/release/libbuzz.so ./buzz.lv2/libbuzz.so
cp -r ./buzz.lv2/ ~/.lv2/buzz.lv2
