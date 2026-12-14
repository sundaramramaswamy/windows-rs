#include "check.h"
#include <algorithm>
#include <winrt/CompositionRust.h>
#include <winrt/Windows.Foundation.h>

using namespace winrt;
using namespace CompositionRust;

static int32_t derived_instances;

struct Derived : BaseT<Derived, Windows::Foundation::IStringable> {
    Derived() : BaseT(7) {
        ++derived_instances;
    }

    ~Derived() {
        --derived_instances;
    }

    int32_t Value() {
        return BaseT::Value() + 1;
    }

    hstring ToString() {
        return L"C++ derived";
    }

    int32_t ProtectedValue() {
        return Doubled();
    }
};

struct Plain : BaseT<Plain> {
    Plain() : BaseT(9) {}
};

void test() {
    check(Base::Instances() == 0);
    {
        Base base(5);
        check(base.Describe() == 5);
        check(get_class_name(base) == L"CompositionRust.Base");
        check(get_abi(base.as<Windows::Foundation::IUnknown>()) == get_abi(base));
    }
    check(Base::Instances() == 0);
    {
        auto derived = make_self<Derived>();
        Base base = *derived;
        check(base.Describe() == 8);
        check(derived->ProtectedValue() == 14);

        auto stringable = base.as<Windows::Foundation::IStringable>();
        check(stringable.ToString() == L"C++ derived");
        check(get_abi(stringable.as<IBase>()) == get_abi(base));
        check(get_abi(base.as<Windows::Foundation::IUnknown>()) ==
            get_abi(stringable.as<Windows::Foundation::IUnknown>()));
        auto iids = get_interfaces(base);
        check(std::find(iids.begin(), iids.end(), guid_of<IBase>()) != iids.end());
        check(std::find(iids.begin(), iids.end(), guid_of<Windows::Foundation::IStringable>()) != iids.end());

        derived = nullptr;
        base = nullptr;
        check(Base::Instances() == 1);
        check(derived_instances == 1);
        check(stringable.as<Base>().Describe() == 8);
    }
    check(Base::Instances() == 0);
    check(derived_instances == 0);
    {
        auto derived = make_self<Derived>();
        Base base = *derived;
        derived = nullptr;
        check(Base::Instances() == 1);
        check(derived_instances == 1);
        check(base.Describe() == 8);
    }
    check(Base::Instances() == 0);
    check(derived_instances == 0);
    {
        Base base = make<Plain>();
        check(base.Describe() == 9);
        check(!base.try_as<Windows::Foundation::IStringable>());
    }
    check(Base::Instances() == 0);
}
