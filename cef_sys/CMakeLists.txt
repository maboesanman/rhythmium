# Copyright (c) 2016 The Chromium Embedded Framework Authors. All rights
# reserved. Use of this source code is governed by a BSD-style license that
# can be found in the LICENSE file.

# See the included README.md file for usage instructions.

# For VS2022 and Xcode 12+ support.
cmake_minimum_required(VERSION 3.21)

# Only generate Debug and Release configuration types.
set(CMAKE_CONFIGURATION_TYPES Debug Release)

# Project name.
project(cef_sys)

# Use folders in the resulting project files.
set_property(GLOBAL PROPERTY USE_FOLDERS ON)

# The cmake crate used by cef_sys/build.rs expects the wrapper in <build>/lib.
set(CMAKE_ARCHIVE_OUTPUT_DIRECTORY ${CMAKE_BINARY_DIR}/lib)
set(CMAKE_LIBRARY_OUTPUT_DIRECTORY ${CMAKE_BINARY_DIR}/lib)

# Add this project's cmake/ directory to the module path.
list(APPEND CMAKE_MODULE_PATH "${CMAKE_CURRENT_SOURCE_DIR}/../cmake")

# Load CEF version variables (CEF_VERSION, CEF_API_VERSION_VALUE).
include(CEFVersion)

# Download and extract CEF.
include(DownloadCEF)
DownloadCEF("${CMAKE_CURRENT_SOURCE_DIR}/../third_party/cef")

# Add the CEF binary distribution's cmake/ directory to the module path.
list(APPEND CMAKE_MODULE_PATH "${CEF_ROOT}/cmake")

set(api_version ${CEF_API_VERSION_VALUE})

# Load the CEF configuration (executes FindCEF.cmake).
find_package(CEF REQUIRED)

if(OS_MAC)
  add_subdirectory(${CEF_LIBCEF_DLL_WRAPPER_PATH} libcef_dll_wrapper)
endif()
