#include <stdio.h>
#include "hello.h"

void hello(User user) {
    printf("Hello from c, %s!\n", user.name);
}