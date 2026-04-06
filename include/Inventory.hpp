#pragma once

#include <raylib.h>
#include <iostream>
#include <vector>
#include <memory>
#include <map>
#include <tuple>

#include "Item.hpp"
#include "Textures.hpp" 

enum class SlotPic{EmptySlot, SelectedSlot};

class Inventory{
public:
    Inventory();
    ~Inventory() = default;

    void Update();

    bool is_open;
    int selected_slot;
    std::vector<std::tuple<SlotPic, std::unique_ptr<Item>>> inventory;
    std::map<SlotPic, Frame> slot_pictures;

private:
    size_t inventory_size;
    size_t open_inventory();


};