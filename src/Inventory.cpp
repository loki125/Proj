#include "Inventory.hpp"

Inventory::Inventory(){
    this->inventory_size = 5;
    this->inventory.resize(this->inventory_size);

    auto sprite_sheet = std::make_shared<Sheet>(objs::PATH, objs::WIDTH, objs::HEIGHT);
    this->slot_pictures[SlotPic::EmptySlot] = Frame(sprite_sheet, 0, 0, 1, 1);
    this->slot_pictures[SlotPic::SelectedSlot] = Frame(sprite_sheet, 1, 0, 1, 1);

    for(auto& [slot_pic, item_ptr] : this->inventory){
        slot_pic = SlotPic::EmptySlot;
        item_ptr = nullptr;
    }

    this->is_open = false;
    this->selected_slot = 0;
}

void Inventory::Update(){
    std::vector<KeyboardKey> keys = {KEY_ONE, KEY_TWO, KEY_THREE, KEY_FOUR, KEY_FIVE};
    for(size_t i = 0; i < keys.size(); i++){
        if(IsKeyPressed(keys[i])){
            this->selected_slot = i;
            break;
        }
    }

    auto& [slot_pic, item_ptr] = this->inventory[this->selected_slot];
    if (this->is_open && item_ptr != nullptr) {
        // We will add this function to Item.hpp to handle pages/buttons!
        item_ptr->UpdateUI(); 
    } else if (!this->is_open && item_ptr != nullptr) {
        // Normal game world update (e.g., weapon cooldowns)
        item_ptr->Update(); 
    }
}
