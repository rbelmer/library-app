
# library app

A library book renting application made as a student project.


## Usage/Examples

**Environnement variables**
```sh
LIBAPP_ADDR="localhost"
LIBAPP_PORT="3306"
LIBAPP_USER="user"
LIBAPP_PASS="a_strong_password"
LIBAPP_DB = "your_db_name"
```
this variables can be set directly in your environnement or in a .env at the execution root.

the .env isn't provided

**Executing the program**

in the project root
```sh
cargo run --release
```
## Todo

- [ ] Implementing GUI
- [ ] Implementing unit testing