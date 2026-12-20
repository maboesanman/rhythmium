# Copyright (c) 2016 The Chromium Embedded Framework Authors. All rights
# reserved. Use of this source code is governed by a BSD-style license that
# can be found in the LICENSE file.

# See the included README.md file for usage instructions.

# For VS2022 and Xcode 12+ support.
cmake_minimum_required(VERSION 3.21)

# Project name.
project(rhythmium)

# Use folders in the resulting project files.
set_property(GLOBAL PROPERTY USE_FOLDERS ON)

# The build/bin and build/lib layout is relied on by the Rust build scripts and
# by `cargo run` (see rhythmium/build.rs and cef_rust/build.rs).
set(CMAKE_ARCHIVE_OUTPUT_DIRECTORY ${CMAKE_BINARY_DIR}/lib)
set(CMAKE_LIBRARY_OUTPUT_DIRECTORY ${CMAKE_BINARY_DIR}/lib)
set(CMAKE_RUNTIME_OUTPUT_DIRECTORY ${CMAKE_BINARY_DIR}/bin)

# Add this project's cmake/ directory to the module path.
list(APPEND CMAKE_MODULE_PATH "${CMAKE_CURRENT_SOURCE_DIR}/cmake")

# Download and extract the CEF binary distribution (executes DownloadCEF.cmake).
include(DownloadCEF)
DownloadCEF("${CMAKE_CURRENT_SOURCE_DIR}/third_party/cef")

# Add the CEF binary distribution's cmake/ directory to the module path.
list(APPEND CMAKE_MODULE_PATH "${CEF_ROOT}/cmake")

# Load the CEF configuration (executes FindCEF.cmake).
find_package(CEF REQUIRED)

# Display configuration settings.
PRINT_CEF_CONFIG()

# Set up corrosion

include(FetchContent)

FetchContent_Declare(
  Corrosion
  GIT_REPOSITORY https://github.com/corrosion-rs/corrosion.git
  GIT_TAG v0.6
)
# Set any global configuration variables such as `Rust_TOOLCHAIN` before this line!
FetchContent_MakeAvailable(Corrosion)

corrosion_import_crate(MANIFEST_PATH ${CMAKE_SOURCE_DIR}/Cargo.toml)
corrosion_set_features(rhythmium FEATURES "bundled")

set(BINARY_NAME "rhythmium")

if(OS_MAC)
  set(INFO_PLIST ./resources/mac/Info.plist)
  set(HELPER_INFO_PLIST ./resources/mac/helper-Info.plist)

  set(HELPER_TARGET "${BINARY_NAME}_helper")
  set(HELPER_OUTPUT_NAME "${BINARY_NAME} Helper")

  # PARTIAL_BUNDLE is the cargo-run-compatible partial app bundle.
  set(APP "${CMAKE_RUNTIME_OUTPUT_DIRECTORY}/${BINARY_NAME}.app")
  set(PARTIAL_BUNDLE "${CMAKE_LIBRARY_OUTPUT_DIRECTORY}/${BINARY_NAME}_partial_bundle.app")
  set(FRAMEWORKS_DIR "${CMAKE_LIBRARY_OUTPUT_DIRECTORY}/Frameworks")

  # Variables referenced from the main Info.plist file.
  set(EXECUTABLE_NAME "${BINARY_NAME}")
  set(PRODUCT_NAME "${BINARY_NAME}")

  # Main Info.plist. This will likely be replaced by cpack eventually.
  set(_main_info_plist "${CMAKE_CURRENT_BINARY_DIR}/Info.plist")
  file(READ "${CMAKE_CURRENT_SOURCE_DIR}/${INFO_PLIST}" _plist_contents)
  string(REPLACE "\${EXECUTABLE_NAME}" "${EXECUTABLE_NAME}" _plist_contents ${_plist_contents})
  string(REPLACE "\${PRODUCT_NAME}" "${PRODUCT_NAME}" _plist_contents ${_plist_contents})
  file(WRITE ${_main_info_plist} ${_plist_contents})

  # Assemble the partial app bundle. Its Contents/Frameworks directory receives
  # the CEF framework via COPY_MAC_FRAMEWORK below and the helper bundles from
  # the loop below.
  add_custom_target(${BINARY_NAME}_partial_bundle ALL
    COMMAND ${CMAKE_COMMAND} -E make_directory
            "${PARTIAL_BUNDLE}/Contents/MacOS"
    COMMAND ${CMAKE_COMMAND} -E make_directory
            "${PARTIAL_BUNDLE}/Contents/Frameworks"
    COMMAND ${CMAKE_COMMAND} -E copy
            "${_main_info_plist}"
            "${PARTIAL_BUNDLE}/Contents/Info.plist"
    # cargo run expects build/lib/Frameworks/Chromium Embedded Framework.framework.
    # Keep that path as a symlink to the real Frameworks directory in the bundle.
    COMMAND ${CMAKE_COMMAND} -E rm -f -r
            "${FRAMEWORKS_DIR}"
    COMMAND ${CMAKE_COMMAND} -E create_symlink
            "${PARTIAL_BUNDLE}/Contents/Frameworks"
            "${FRAMEWORKS_DIR}"
    VERBATIM)

  add_dependencies(${BINARY_NAME}_partial_bundle cef_helper)

  # Copy the CEF framework into the partial bundle using the distribution macro
  # (it creates the Versions/A layout and symlinks instead of dereferencing them).
  COPY_MAC_FRAMEWORK(${BINARY_NAME}_partial_bundle "${CEF_BINARY_DIR}" "${PARTIAL_BUNDLE}")

  # Create the multiple Helper app bundle targets inside Contents/Frameworks.
  foreach(_suffix_list ${CEF_HELPER_APP_SUFFIXES})
    # Convert to a list and extract the suffix values.
    string(REPLACE ":" ";" _suffix_list ${_suffix_list})
    list(GET _suffix_list 0 _name_suffix)
    list(GET _suffix_list 1 _target_suffix)
    list(GET _suffix_list 2 _plist_suffix)

    # Define Helper target and output names.
    set(_helper_target "${HELPER_TARGET}${_target_suffix}")
    set(_helper_output_name "${HELPER_OUTPUT_NAME}${_name_suffix}")
    set(_helper_app "${PARTIAL_BUNDLE}/Contents/Frameworks/${_helper_output_name}.app")

    # Create Helper-specific variants of the helper-Info.plist file. Do this
    # manually because the configure_file command (which is executed as part of
    # MACOSX_BUNDLE_INFO_PLIST) uses global env variables and would insert the
    # wrong values with multiple targets.
    set(_helper_info_plist "${CMAKE_CURRENT_BINARY_DIR}/${BINARY_NAME}-helper-Info${_target_suffix}.plist")
    file(READ "${CMAKE_CURRENT_SOURCE_DIR}/${HELPER_INFO_PLIST}" _plist_contents)
    string(REPLACE "\${EXECUTABLE_NAME}" "${_helper_output_name}" _plist_contents ${_plist_contents})
    string(REPLACE "\${PRODUCT_NAME}" "${_helper_output_name}" _plist_contents ${_plist_contents})
    string(REPLACE "\${BUNDLE_ID_SUFFIX}" "${_plist_suffix}" _plist_contents ${_plist_contents})
    file(WRITE ${_helper_info_plist} ${_plist_contents})

    add_custom_target(${_helper_target} ALL
      COMMAND ${CMAKE_COMMAND} -E make_directory
              "${_helper_app}/Contents/MacOS"
      COMMAND ${CMAKE_COMMAND} -E copy
              "${CMAKE_RUNTIME_OUTPUT_DIRECTORY}/cef_helper"
              "${_helper_app}/Contents/MacOS/${_helper_output_name}"
      COMMAND ${CMAKE_COMMAND} -E copy
              "${_helper_info_plist}"
              "${_helper_app}/Contents/Info.plist"
      VERBATIM
    )

    add_dependencies(${_helper_target} cef_helper)
    add_dependencies(${BINARY_NAME}_partial_bundle ${_helper_target})
  endforeach()

  # Assemble the final app bundle from the partial bundle plus the main binary.
  add_custom_target(${BINARY_NAME}_app ALL
    COMMAND ${CMAKE_COMMAND} -E rm -f -r
            "${APP}"
    COMMAND ${CMAKE_COMMAND} -E copy_directory
            "${PARTIAL_BUNDLE}"
            "${APP}"
    COMMAND ${CMAKE_COMMAND} -E copy
            "${CMAKE_RUNTIME_OUTPUT_DIRECTORY}/${BINARY_NAME}"
            "${APP}/Contents/MacOS/${BINARY_NAME}"
    VERBATIM)

  add_dependencies(${BINARY_NAME}_app ${BINARY_NAME} ${BINARY_NAME}_partial_bundle)
elseif(OS_LINUX)
  set(PARTIAL_BUNDLE "${CMAKE_LIBRARY_OUTPUT_DIRECTORY}/${BINARY_NAME}_partial_bundle")
  corrosion_set_features(cef_helper FEATURES "bundled")

  add_custom_target(${BINARY_NAME}_partial_bundle ALL
    COMMAND ${CMAKE_COMMAND} -E make_directory
            "${PARTIAL_BUNDLE}"
    VERBATIM)

  add_dependencies(${BINARY_NAME}_partial_bundle cef_helper)

  # Copy the CEF binary and resource files using the macros from the CEF
  # binary distribution's cef_macros.cmake.
  COPY_FILES(${BINARY_NAME}_partial_bundle "${CEF_BINARY_FILES}" "${CEF_BINARY_DIR}" "${PARTIAL_BUNDLE}")
  COPY_FILES(${BINARY_NAME}_partial_bundle "${CEF_RESOURCE_FILES}" "${CEF_RESOURCE_DIR}" "${PARTIAL_BUNDLE}")
  if(EXISTS "${CEF_BINARY_DIR}/libminigbm.so")
    COPY_FILES(${BINARY_NAME}_partial_bundle "libminigbm.so" "${CEF_BINARY_DIR}" "${PARTIAL_BUNDLE}")
  endif()
  COPY_SINGLE_FILE(${BINARY_NAME}_partial_bundle "${CMAKE_RUNTIME_OUTPUT_DIRECTORY}/cef_helper" "${PARTIAL_BUNDLE}/cef_helper")
  SET_LINUX_SUID_PERMISSIONS(${BINARY_NAME}_partial_bundle "${PARTIAL_BUNDLE}/chrome-sandbox")
endif()
