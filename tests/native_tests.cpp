#include "neo_engine.hpp"
#include "neo_platform.h"

#include <cassert>

int main() {
    const auto info = neo::engine_info();
    assert(info.name == "NeoEngine");
    assert(info.api_version == 1U);
    assert(std::string_view(neo_platform_name()) == "NeoOS-hosted");
    assert(neo_platform_api_version() == 1U);
    return 0;
}
