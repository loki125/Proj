#pragma once

#include <raylib.h>
#include <string>
#include <vector>
#include <memory>

#define BLOCK_SIZE 16.0f

namespace Ani {
    constexpr const char* PATH = "../animations/Ani.png";
    constexpr float HEIGHT = 320.0f; 
    constexpr float WIDTH = 512.0f;
}

namespace objs {
    constexpr const char* PATH = "../objects/Ani.png";
    constexpr float HEIGHT = 256.0f; 
    constexpr float WIDTH = 512.0f;
}

struct Sheet {
    Texture2D texture;
    float height;
    float width;

    Sheet(const std::string& sheet_path, float width, float height) {
        this->texture = LoadTexture(sheet_path.c_str());
        this->width = width;
        this->height = height;
    }

    ~Sheet() {
        UnloadTexture(this->texture);
    }

    Sheet(const Sheet&) = delete;
    Sheet& operator=(const Sheet&) = delete;
};

struct Frame {
    std::shared_ptr<Sheet> sheet;
    Rectangle sourceRec;

    Frame(std::shared_ptr<Sheet> sheet, float x_block, float y_block, float width, float height) {
        this->sheet = sheet;
        this->sourceRec = { 
            x_block * width  * BLOCK_SIZE, 
            y_block * height * BLOCK_SIZE, 
            width * BLOCK_SIZE, 
            height * BLOCK_SIZE
        };
    }
};

class Animation {
public:
    std::vector<Frame> frames_vector;
    size_t frame_amount;
    size_t curr_frame;
    float frame_timer;

    Animation(std::shared_ptr<Sheet> sheet, int start_column, int end_column, int start_row, int end_row, float frame_width, float frame_height, size_t frame_amount) {
        this->frame_amount = frame_amount;
        this->frames_vector.reserve(frame_amount);
        size_t count = 0;
        
        // Loop over the grid of the sprite sheet
        for(int y = start_row; y < end_row; y++) {
            for(int x = start_column; x < end_column; x++) {
                if (count >= frame_amount) break;
                
                this->frames_vector.emplace_back(sheet, (float)x, (float)y, frame_width, frame_height);
                count++;
            }

            if (count >= frame_amount) break; 
        
        }
        
        this->curr_frame = 0;
        this->frame_timer = 0.0f;
    }

    void draw_frame(Vector2 position) {
        if (frames_vector.empty()) return; // Safety check
        
        Frame& current = frames_vector.at(curr_frame);
        DrawTextureRec(
            current.sheet->texture, 
            current.sourceRec,
            position, 
            WHITE
        );
    }
};

enum class PlayerAni{IDLE, RUNRIGHT, RUNLEFT};

namespace PlayerAnimConfig {
    // -- IDLE ROTATION ANIMATION (Rows 2 to 5) --
    constexpr int IDLE_START_COL = 0;
    constexpr int IDLE_END_COL   = 5;
    constexpr int IDLE_START_ROW = 2;
    constexpr int IDLE_END_ROW   = 6;
    constexpr size_t IDLE_FRAMES = 20;

    // -- RUN RIGHT ANIMATION (Row 1) --
    constexpr int RUN_RIGHT_START_COL = 0;
    constexpr int RUN_RIGHT_END_COL   = 5; // MUST be 5, not 0!
    constexpr int RUN_RIGHT_START_ROW = 1;
    constexpr int RUN_RIGHT_END_ROW   = 2;
    constexpr size_t RUN_RIGHT_FRAMES = 5;

    // -- RUN LEFT ANIMATION (Row 0) --
    constexpr int RUN_LEFT_START_COL = 0;
    constexpr int RUN_LEFT_END_COL   = 5; // MUST be 5, not 1!
    constexpr int RUN_LEFT_START_ROW = 0;
    constexpr int RUN_LEFT_END_ROW   = 1;
    constexpr size_t RUN_LEFT_FRAMES = 5;
};
