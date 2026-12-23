
# Library app

A library book renting application made as a student project.


## Usage/Examples

**Environment variables**
```sh
LIBAPP_ADDR="localhost"
LIBAPP_PORT="3306"
LIBAPP_USER="user"
LIBAPP_PASS="a_strong_password"
LIBAPP_DB = "your_db_name"
```
These variables can be set directly in your environment or in a .env at the execution root.

The .env isn't provided

**Executing the program**

in the project root
```sh
cargo run --release
```
## To-do

- [ ] Implementing GUI
- [ ] Implementing unit testing