# 复数消元与三角回代使用标量基本块，实数源码保留编译器默认优化。
if(CMAKE_C_COMPILER_ID STREQUAL "GNU")
    set_property(SOURCE
        "${CMAKE_CURRENT_SOURCE_DIR}/Source/klu_z.c"
        "${CMAKE_CURRENT_SOURCE_DIR}/Source/klu_zl.c"
        APPEND PROPERTY COMPILE_OPTIONS -fno-tree-slp-vectorize)
endif()
