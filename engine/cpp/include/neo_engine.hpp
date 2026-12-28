#ifndef NEO_ENGINE_HPP
#define NEO_ENGINE_HPP

#include <cstdint>
#include <string_view>

namespace neo {
struct EngineInfo {
    std::string_view name;
    std::uint32_t api_version;
};

EngineInfo engine_info() noexcept;
} // namespace neo

#endif
